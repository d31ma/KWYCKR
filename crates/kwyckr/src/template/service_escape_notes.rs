use super::script_service_references::ScriptServiceReferences;
use super::{ServiceDefinition, ServiceRegistry};
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) struct ServiceEscapeNotes;

impl ServiceEscapeNotes {
    const SCRIPT_EXTENSIONS: [&'static str; 2] = ["js", "ts"];

    pub(crate) fn of(services: &ServiceRegistry, project_root: &Path) -> Vec<String> {
        let known = services.names();
        services
            .iter()
            .filter_map(|(name, definition)| Self::note(project_root, name, definition, &known))
            .collect()
    }

    fn note(
        project_root: &Path,
        name: &str,
        definition: &ServiceDefinition,
        known: &BTreeSet<String>,
    ) -> Option<String> {
        let path = definition
            .script_path()
            .filter(|path| Self::is_script(path))?;
        let source = std::fs::read_to_string(path).ok()?;
        let line = ScriptServiceReferences::escape_line(path, &source)?;
        let mut named = ScriptServiceReferences::named(path, &source, known);
        named.insert(name.to_owned());
        let relative = path.strip_prefix(project_root).unwrap_or(path);
        Some(Self::text(
            &yckr_core::portable_path::PortablePath::of(relative),
            (line, Self::source_line(&source, line)),
            name,
            (known.len(), known.len() - named.len()),
        ))
    }

    fn is_script(path: &Path) -> bool {
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| Self::SCRIPT_EXTENSIONS.contains(&extension))
    }

    fn source_line(source: &str, line: usize) -> &str {
        source.lines().nth(line - 1).unwrap_or_default().trim()
    }

    fn text(relative: &str, place: (usize, &str), name: &str, counts: (usize, usize)) -> String {
        format!(
            "{relative}:{}: `{}` passes `this` to code that yckr --kw cannot follow, so a page that uses service '{name}' loads all {} services ({} more than it names). Keep `this` inside the class, or bind only its own methods, as in this.name.bind(this) or [this.first, this.second].map((way) => way.bind(this)) (ADR 0156).",
            place.0, place.1, counts.0, counts.1
        )
    }
}
