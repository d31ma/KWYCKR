use super::ServiceDefinition;
use super::closed_class::ClosedClass;
use super::nearest_name::NearestName;
use super::rust_view_members::RustViewMembers;
use crate::go::GoTable;
use crate::route_types::{Shape, TypeText};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use yckr_core::companion_names::camel_case;
use yckr_core::lower_first::lower_first;

#[derive(Debug)]
pub(super) enum ViewMembers {
    Listed {
        extension: String,
        types: BTreeMap<String, String>,
    },
    Written {
        words: BTreeSet<String>,
    },
}

impl ViewMembers {
    const OPEN_LANGUAGES: [&'static str; 4] = ["js", "mjs", "ts", "mts"];
    const SHORTEST_HINT: usize = 3;

    pub(super) fn read(service: &ServiceDefinition) -> Option<Self> {
        let path = service.view_source()?;
        let extension = path.extension()?.to_str()?;
        let source = std::fs::read_to_string(path).ok()?;
        Self::of(extension, path, &source, service.class())
    }

    pub(super) fn has(&self, member: &str) -> bool {
        match self {
            Self::Listed { types, .. } => types.contains_key(member),
            Self::Written { words } => {
                let plain = NearestName::plain(member);
                words.iter().any(|word| NearestName::plain(word) == plain)
            }
        }
    }

    pub(super) fn names(&self) -> Vec<String> {
        match self {
            Self::Listed { types, .. } => types.keys().cloned().collect(),
            Self::Written { .. } => Vec::new(),
        }
    }

    pub(super) fn hints(&self) -> Vec<String> {
        match self {
            Self::Listed { .. } => self.names(),
            Self::Written { words } => words
                .iter()
                .filter(|word| word.len() >= Self::SHORTEST_HINT)
                .map(|word| lower_first(&camel_case(word)))
                .collect(),
        }
    }

    pub(super) fn extension(&self) -> &str {
        match self {
            Self::Listed { extension, .. } => extension,
            Self::Written { .. } => "",
        }
    }

    pub(super) fn shape(&self, member: &str) -> Option<Shape> {
        match self {
            Self::Listed { extension, types } => types
                .get(member)
                .filter(|kind| !kind.is_empty())
                .and_then(|kind| TypeText::shape(extension, kind).ok()),
            Self::Written { .. } => None,
        }
    }

    fn of(extension: &str, path: &Path, source: &str, class: &str) -> Option<Self> {
        match extension {
            "rs" => Self::listed(extension, RustViewMembers::read(path, source, class)),
            "go" => Self::listed(extension, Self::go_types(path, source, class)),
            open if Self::OPEN_LANGUAGES.contains(&open) => None,
            _ => Self::written(extension, source, class),
        }
    }

    fn listed(extension: &str, types: Option<BTreeMap<String, String>>) -> Option<Self> {
        types.map(|types| Self::Listed {
            extension: extension.to_owned(),
            types,
        })
    }

    fn go_types(path: &Path, source: &str, class: &str) -> Option<BTreeMap<String, String>> {
        let table = GoTable {
            source,
            source_path: &path.to_string_lossy(),
            class,
            excluded: &[],
            extra: "",
            needs: "",
        };
        table.member_types().map(BTreeMap::from_iter)
    }

    fn written(extension: &str, source: &str, class: &str) -> Option<Self> {
        ClosedClass::is_closed(extension, source, class).then(|| Self::Written {
            words: Self::words(source),
        })
    }

    fn words(source: &str) -> BTreeSet<String> {
        source
            .split(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    }
}
