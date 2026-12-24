use super::script_need_field::ScriptNeedField;
use super::script_need_fields::ScriptNeedFields;
use crate::Failure;
use crate::KwyckrCode;
use crate::template::{ServiceDefinition, ServiceRegistry};
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::lower_first::lower_first;

pub(super) struct ScriptNeedNames<'a> {
    snapshot_root: &'a Path,
    services: &'a ServiceRegistry,
}

impl<'a> ScriptNeedNames<'a> {
    const CODE: u16 = 2015;
    const NAMED: &'static str = "@Named";
    const QUOTES: [char; 2] = ['"', '\''];

    pub(super) const fn new(snapshot_root: &'a Path, services: &'a ServiceRegistry) -> Self {
        Self {
            snapshot_root,
            services,
        }
    }

    pub(super) fn refuse(&self, service: &ServiceDefinition) -> Result<(), Failure> {
        service
            .script_path()
            .filter(|path| ScriptNeedFields::is_script(path))
            .map_or(Ok(()), |path| self.refuse_file(service.class(), path))
    }

    pub(super) fn refuse_delegates(&self) -> Result<(), Failure> {
        self.services
            .delegates()
            .iter()
            .try_for_each(|(class, path)| self.refuse_file(class, path))
    }

    fn refuse_file(&self, class: &str, path: &Path) -> Result<(), Failure> {
        ScriptNeedFields::read(class, path)
            .iter()
            .find_map(|field| Some(self.failure(path, field, self.meant_by(field)?)))
            .map_or(Ok(()), Err)
    }

    fn meant_by(&self, field: &ScriptNeedField) -> Option<(&str, &str)> {
        if self.services.get(&field.name).is_some() {
            return None;
        }
        match field.markers.split_once(Self::NAMED) {
            Some((_, argument)) => self.named_service(argument),
            None => self.meant_service(&field.name, &field.type_name),
        }
    }

    fn named_service(&self, argument: &str) -> Option<(&str, &str)> {
        self.classes().find(|(_, class)| {
            Self::QUOTES
                .iter()
                .any(|quote| argument.contains(&format!("{quote}{class}{quote}")))
        })
    }

    fn classes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.services
            .iter()
            .map(|(instance, service)| (instance.as_str(), service.class()))
    }

    fn meant_service(&self, name: &str, field_type: &str) -> Option<(&str, &str)> {
        self.classes().find(|(_, class)| {
            [field_type, name].contains(&Self::wanted(class, field_type).as_str())
        })
    }

    fn wanted(class: &str, field_type: &str) -> String {
        if field_type.is_empty() {
            return lower_first(class);
        }
        class.to_owned()
    }

    fn failure(&self, path: &Path, field: &ScriptNeedField, service: (&str, &str)) -> Failure {
        let ScriptNeedField { name, start, .. } = field;
        let (instance, class) = service;
        let relative = path.strip_prefix(self.snapshot_root).unwrap_or(path);
        let portable = yckr_core::portable_path::PortablePath::of(relative);
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!(
                "The @Needs field '{name}' names no client service, so it would stay undefined. The page fills a Needs field by the name of the service: {class} is '{instance}'."
            ),
            Some(format!("Rename the field to '{instance}'.")),
            source_span(&portable, *start, start + name.len()),
        ))
    }
}
