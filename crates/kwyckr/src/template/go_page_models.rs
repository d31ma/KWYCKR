use crate::route_types::{Model, ModelTable, Record};
use std::path::Path;
use yckr_core::lower_first::lower_first;

pub(super) struct GoPageModels;

impl GoPageModels {
    const TAG_START: &'static str = "json:\"";

    pub(super) fn named(project_root: &Path, mut table: ModelTable) -> ModelTable {
        let paths = table.paths.clone();
        table
            .models
            .iter_mut()
            .filter_map(|(name, model)| Some((paths.get(name)?, Self::record(model)?)))
            .for_each(|(path, record)| Self::name_fields(&project_root.join(path), record));
        table
    }

    const fn record(model: &mut Model) -> Option<&mut Record> {
        match model {
            Model::Record(record) => Some(record),
            Model::Alias(_) => None,
        }
    }

    fn name_fields(path: &Path, record: &mut Record) {
        let source = std::fs::read_to_string(path).unwrap_or_default();
        record.open |= source.lines().any(Self::is_embedded);
        record
            .fields
            .iter_mut()
            .filter(|field| !Self::is_tagged(&source, &field.name))
            .for_each(|field| field.name = lower_first(&field.name));
    }

    fn is_tagged(source: &str, name: &str) -> bool {
        let tag = format!("{}{name}", Self::TAG_START);
        ["\"", ","]
            .iter()
            .any(|end| source.contains(&format!("{tag}{end}")))
    }

    fn is_embedded(line: &str) -> bool {
        let declaration = line.split('`').next().unwrap_or_default().trim();
        let kind = declaration.trim_start_matches('*');
        let starts_a_name = kind.starts_with(|letter: char| letter.is_ascii_alphabetic());
        starts_a_name && !kind.contains(char::is_whitespace)
    }
}
