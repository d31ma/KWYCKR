use super::rust_private_read::RustPrivateRead;
use super::view_members::ViewMembers;
use super::view_place::ViewPlace;
use super::view_problem::ViewProblem;
use super::view_scope::ViewScope;
use super::view_type::ViewType;
use super::{ClientViewRenderer, ServiceRegistry};
use crate::route_types::{Model, Record, Shape};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use yckr_core::sorted_json::SortedJson;
use yckr_diagnostics::Diagnostic;

pub(super) struct ViewExpressionCheck<'a> {
    services: &'a ServiceRegistry,
    members: BTreeMap<String, Option<ViewMembers>>,
    reported: BTreeSet<String>,
    found: Vec<Diagnostic>,
}

impl<'a> ViewExpressionCheck<'a> {
    const MOST_ALIASES: usize = 32;

    pub(super) const fn new(services: &'a ServiceRegistry) -> Self {
        Self {
            services,
            members: BTreeMap::new(),
            reported: BTreeSet::new(),
            found: Vec::new(),
        }
    }

    pub(super) fn into_found(self) -> Vec<Diagnostic> {
        self.found
    }

    pub(super) fn read(
        &mut self,
        value: &Value,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) -> ViewType {
        match Self::text(value, "k") {
            "id" => self.name(Self::text(value, "n"), scope, place),
            "get" => self.member(value, scope, place),
            "idx" => self.read(&value["o"], scope, place).item(),
            "await" => self.read(&value["e"], scope, place),
            "call" => self.call(value, scope, place),
            _ => self.read_parts(value, scope, place),
        }
    }

    pub(super) fn read_owner_path(&mut self, path: &str, scope: &ViewScope, place: &ViewPlace<'_>) {
        let parts = path.split_once('.');
        let owned = parts.filter(|(owner, _)| scope.property(owner).is_none());
        if let Some((owner, member)) = owned {
            self.service_member(owner, member, path.to_owned(), place);
        }
    }

    fn text<'b>(value: &'b Value, key: &str) -> &'b str {
        value.get(key).and_then(Value::as_str).unwrap_or_default()
    }

    fn read_parts(&mut self, value: &Value, scope: &ViewScope, place: &ViewPlace<'_>) -> ViewType {
        let members = value.as_object().into_iter().flat_map(SortedJson::values);
        let items = value.as_array().into_iter().flatten();
        for part in members.chain(items) {
            self.read(part, scope, place);
        }
        ViewType::Unknown
    }

    fn call(&mut self, value: &Value, scope: &ViewScope, place: &ViewPlace<'_>) -> ViewType {
        self.read_parts(&value["a"], scope, place);
        self.check_called_name(&value["c"], scope, place);
        self.read(&value["c"], scope, place)
    }

    fn check_called_name(&mut self, called: &Value, scope: &ViewScope, place: &ViewPlace<'_>) {
        let name = Self::text(called, "n");
        let known = [
            name.is_empty(),
            scope.is_open(),
            scope.name(name).is_some(),
            self.services.get(name).is_some(),
        ];
        if !known.contains(&true) {
            self.report(&ViewProblem::unknown_name(name), place);
        }
    }

    fn name(&mut self, name: &str, scope: &ViewScope, place: &ViewPlace<'_>) -> ViewType {
        let known = scope.name(name).cloned();
        let service = self
            .services
            .get(name)
            .map(|_| ViewType::Service(name.to_owned()));
        known.or(service).unwrap_or_else(|| {
            self.check_unknown_name(name, place);
            ViewType::Unknown
        })
    }

    fn check_unknown_name(&mut self, name: &str, place: &ViewPlace<'_>) {
        let built_in = ClientViewRenderer::VIEW_ROOTS.contains(&name);
        let capital = name.starts_with(|letter: char| letter.is_ascii_uppercase());
        if [built_in, capital] == [false, true] {
            self.report(&ViewProblem::unknown_name(name), place);
        }
    }

    fn member(&mut self, value: &Value, scope: &ViewScope, place: &ViewPlace<'_>) -> ViewType {
        let member = Self::text(value, "p");
        let path = Self::path(value);
        match self.read(&value["o"], scope, place) {
            ViewType::Service(instance) => self.service_member(&instance, member, path, place),
            ViewType::Value { extension, shape } => {
                self.field((&extension, &shape), member, path, place)
            }
            ViewType::Unknown => ViewType::Unknown,
        }
    }

    fn path(value: &Value) -> String {
        match Self::text(value, "k") {
            "id" => Self::text(value, "n").to_owned(),
            "get" => format!("{}.{}", Self::path(&value["o"]), Self::text(value, "p")),
            "idx" => format!("{}[{}]", Self::path(&value["o"]), value["i"]),
            "call" => format!("{}()", Self::path(&value["c"])),
            "await" => Self::path(&value["e"]),
            _ => String::from("value"),
        }
    }

    fn service_member(
        &mut self,
        instance: &str,
        member: &str,
        path: String,
        place: &ViewPlace<'_>,
    ) -> ViewType {
        self.load_members(instance);
        let members = self.members.get(instance).and_then(Option::as_ref);
        let Some(members) = members else {
            return ViewType::Unknown;
        };
        if members.has(member) {
            return ViewType::value(members.extension(), members.shape(member));
        }
        let problem = self.missing_member(instance, member, path, members);
        self.report_missing(problem.as_ref(), place);
        ViewType::Unknown
    }

    fn report_missing(&mut self, problem: Option<&ViewProblem>, place: &ViewPlace<'_>) {
        if let Some(problem) = problem {
            self.report(problem, place);
        }
    }

    fn load_members(&mut self, instance: &str) {
        let services = self.services;
        self.members
            .entry(instance.to_owned())
            .or_insert_with(|| services.get(instance).and_then(ViewMembers::read));
    }

    fn missing_member(
        &self,
        instance: &str,
        member: &str,
        path: String,
        members: &ViewMembers,
    ) -> Option<ViewProblem> {
        let service = self.services.get(instance)?;
        let class = service.class();
        let problem = match RustPrivateRead::method(service, member) {
            Some(method) => ViewProblem::private_method(path, member, class, &method),
            None => ViewProblem::service_member(
                path,
                member,
                class,
                (members.extension(), &members.names(), &members.hints()),
            ),
        };
        Some(problem)
    }

    fn field(
        &mut self,
        (extension, shape): (&str, &Shape),
        member: &str,
        path: String,
        place: &ViewPlace<'_>,
    ) -> ViewType {
        let Some((model, record)) = self.record(extension, shape) else {
            return ViewType::Unknown;
        };
        let field = record.fields.iter().find(|field| field.name == member);
        let Some(field) = field else {
            let names: Vec<String> = record
                .fields
                .iter()
                .map(|field| field.name.clone())
                .collect();
            self.report(
                &ViewProblem::model_field(path, member, model, &names),
                place,
            );
            return ViewType::Unknown;
        };
        ViewType::value(extension, Some(field.shape.clone()))
    }

    fn record(&self, extension: &str, shape: &Shape) -> Option<(&'a str, &'a Record)> {
        let table = self.services.view_models(extension)?;
        let mut name = Self::model_name(shape)?;
        for _ in 0..Self::MOST_ALIASES {
            let (model, declared) = table.models.get_key_value(name)?;
            match declared {
                Model::Record(record) => return (!record.open).then_some((model, record)),
                Model::Alias(alias) => name = Self::model_name(alias)?,
            }
        }
        None
    }

    fn model_name(shape: &Shape) -> Option<&str> {
        match shape.inner() {
            Shape::Model(name) => Some(name),
            _ => None,
        }
    }

    fn report(&mut self, problem: &ViewProblem, place: &ViewPlace<'_>) {
        let found = problem.diagnostic(place);
        if self.reported.insert(found.message.clone()) {
            self.found.push(found);
        }
    }
}
