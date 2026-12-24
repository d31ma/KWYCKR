use super::script_need_field::ScriptNeedField;
use super::script_need_fields::ScriptNeedFields;
use crate::Failure;
use crate::KwyckrCode;
use crate::template::{ServiceDefinition, ServiceRegistry};
use std::collections::BTreeSet;
use std::path::Path;
use yckr_core::event_resource::EventResource;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::lower_first::lower_first;

pub(super) struct UnfilledScriptNeeds<'a> {
    snapshot_root: &'a Path,
    services: &'a ServiceRegistry,
    providers: BTreeSet<String>,
    passed: Option<BTreeSet<String>>,
}

impl<'a> UnfilledScriptNeeds<'a> {
    const CODE: u16 = 2015;
    const BEHAVIORS: &'static str = "behaviors";
    const LISTED_NAMES: usize = 40;
    const PROVIDER_FOLDERS: [&'static str; 7] = [
        "client/stores",
        "client/remotes",
        "client/clients",
        "client/repositories",
        "client/delegates",
        "client/helpers",
        "client/converters",
    ];

    pub(super) fn new(
        snapshot_root: &'a Path,
        services: &'a ServiceRegistry,
        passed: Option<BTreeSet<String>>,
    ) -> Result<Self, Failure> {
        let folders = Self::PROVIDER_FOLDERS
            .iter()
            .map(|folder| Self::folder_providers(snapshot_root, folder))
            .collect::<Result<Vec<_>, Failure>>()?;
        Ok(Self {
            snapshot_root,
            services,
            providers: folders.into_iter().flatten().collect(),
            passed,
        })
    }

    fn folder_providers(snapshot_root: &Path, folder: &str) -> Result<Vec<String>, Failure> {
        let paths =
            crate::annotation_modules::Discovery::role_paths(snapshot_root, Path::new(folder))?;
        Ok(paths
            .iter()
            .filter_map(|path| Self::provider(path))
            .collect())
    }

    fn provider(path: &Path) -> Option<String> {
        ScriptNeedFields::is_script(path)
            .then(|| path.file_stem()?.to_str().map(str::to_owned))
            .flatten()
    }

    pub(super) fn refuse_all(&self) -> Result<(), Failure> {
        self.services
            .iter()
            .try_for_each(|(_, service)| self.refuse_service(service))?;
        self.services
            .delegates()
            .iter()
            .try_for_each(|(class, path)| self.refuse_file((class, path), false))
    }

    fn refuse_service(&self, service: &ServiceDefinition) -> Result<(), Failure> {
        service
            .script_path()
            .filter(|path| ScriptNeedFields::is_script(path))
            .map_or(Ok(()), |path| {
                self.refuse_file((service.class(), path), service.is_prototype())
            })
    }

    fn refuse_file(&self, (class, path): (&str, &Path), prototype: bool) -> Result<(), Failure> {
        let local = Self::local_classes(path);
        ScriptNeedFields::read(class, path)
            .iter()
            .filter(|field| !self.is_provided(field, &local))
            .find(|field| !self.is_passed(field, prototype))
            .map_or(Ok(()), |field| Err(self.failure(class, path, field)))
    }

    fn local_classes(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|source| crate::annotation_layout::declaration_names(path, &source).ok())
            .unwrap_or_default()
    }

    fn is_provided(&self, field: &ScriptNeedField, local: &[String]) -> bool {
        let page_name = [
            self.services.get(&field.name).is_some(),
            EventResource::CLIENT_NAMES.contains(&field.name.as_str()),
            field.name == Self::BEHAVIORS,
        ];
        let class_name = self
            .providers
            .iter()
            .chain(local)
            .any(|class| Self::names_class(field, class));
        page_name.contains(&true) || class_name
    }

    fn names_class(field: &ScriptNeedField, class: &str) -> bool {
        let written = [&field.type_name, &field.markers]
            .into_iter()
            .flat_map(|text| text.split(|letter| !ScriptNeedFields::is_word_character(letter)));
        lower_first(class) == field.name || written.into_iter().any(|word| word == class)
    }

    fn is_passed(&self, field: &ScriptNeedField, prototype: bool) -> bool {
        prototype
            && self
                .passed
                .as_ref()
                .is_none_or(|names| names.contains(&field.name))
    }

    fn known_names(&self) -> String {
        let mut names = self.services.names();
        names.extend(self.providers.iter().map(|class| lower_first(class)));
        let listed: Vec<String> = names.iter().take(Self::LISTED_NAMES).cloned().collect();
        format!(
            "{}{}",
            listed.join(", "),
            Self::more_names(names.len() - listed.len())
        )
    }

    fn more_names(count: usize) -> String {
        if count == 0 {
            return String::new();
        }
        format!(" and {count} more")
    }

    fn failure(&self, class: &str, path: &Path, field: &ScriptNeedField) -> Failure {
        let ScriptNeedField { name, start, .. } = field;
        let relative = path.strip_prefix(self.snapshot_root).unwrap_or(path);
        let portable = yckr_core::portable_path::PortablePath::of(relative);
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!(
                "The @Needs field '{name}' of {class} matches nothing that the page can fill, so it would stay undefined. Names in this project: {}. Names that every page has: {}.",
                self.known_names(),
                EventResource::CLIENT_NAMES.join(", ")
            ),
            Some(String::from(
                "Rename the field to one of these names, or remove it. A service with one instance for each component also gets a property that the page passes to the component under the same name.",
            )),
            source_span(&portable, *start, start + name.len()),
        ))
    }
}
