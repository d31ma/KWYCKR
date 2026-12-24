use super::script_service_references::ScriptServiceReferences;
use crate::Failure;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use yckr_core::lower_first::lower_first;

#[derive(Clone, Debug, Default)]
pub(crate) struct ScriptDelegates {
    paths: BTreeMap<String, PathBuf>,
}

impl ScriptDelegates {
    pub(super) const FOLDER: &'static str = "client/delegates";
    const EXTENSIONS: [&'static str; 2] = ["js", "ts"];

    pub(super) fn read(project_root: &Path) -> Result<Self, Failure> {
        let folder = Path::new(Self::FOLDER);
        let paths = crate::annotation_modules::Discovery::role_paths(project_root, folder)?;
        Ok(Self {
            paths: paths
                .into_iter()
                .filter(|path| Self::is_script(path))
                .filter_map(|path| Some((Self::class(&path)?, project_root.join(path))))
                .collect(),
        })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &Path)> {
        self.paths
            .iter()
            .map(|(class, path)| (class.as_str(), path.as_path()))
    }

    pub(super) fn services(&self, source: &str, known: &BTreeSet<String>) -> BTreeSet<String> {
        self.held(source)
            .into_iter()
            .filter_map(|class| self.paths.get(class))
            .filter_map(|path| Some((path, std::fs::read_to_string(path).ok()?)))
            .flat_map(|(path, text)| ScriptServiceReferences::read(path, &text, known))
            .collect()
    }

    fn held(&self, source: &str) -> BTreeSet<&str> {
        let mut held = BTreeSet::new();
        let mut pending = self.named(source);
        while let Some(class) = pending.pop_first() {
            pending.extend(self.next(class, &mut held));
        }
        held
    }

    fn next<'a>(&'a self, class: &'a str, held: &mut BTreeSet<&'a str>) -> BTreeSet<&'a str> {
        self.paths
            .get(class)
            .filter(|_| held.insert(class))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|source| self.named(&source))
            .unwrap_or_default()
    }

    fn named(&self, source: &str) -> BTreeSet<&str> {
        self.paths
            .keys()
            .map(String::as_str)
            .filter(|class| source.contains(*class) || source.contains(&lower_first(class)))
            .collect()
    }

    fn is_script(path: &Path) -> bool {
        path.extension()
            .and_then(OsStr::to_str)
            .is_some_and(|extension| Self::EXTENSIONS.contains(&extension))
    }

    fn class(path: &Path) -> Option<String> {
        path.file_stem().and_then(OsStr::to_str).map(str::to_owned)
    }
}
