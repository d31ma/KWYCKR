use std::path::Path;
use yckr_core::source_places::SourcePlaces;
use yckr_core::source_position::SourcePosition;
use yckr_diagnostics::SourceSpan;

pub(crate) struct SourceLocation;

impl SourceLocation {
    pub(crate) fn describe(project_root: &Path, span: &SourceSpan) -> String {
        Self::position(project_root, span).map_or_else(
            || span.file.clone(),
            |position| format!("{}:{position}", span.file),
        )
    }

    fn position(project_root: &Path, span: &SourceSpan) -> Option<SourcePosition> {
        if SourcePlaces::names_whole_file(span) {
            return None;
        }
        let source = std::fs::read_to_string(project_root.join(&span.file)).ok()?;
        let start = usize::try_from(span.start).ok()?;
        SourcePosition::at(&source, start)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::SourceLocation;
    use yckr_diagnostics::SourceSpan;

    fn shown(source: &str, start: u64, end: u64) -> String {
        let project = tempfile::tempdir().expect("project");
        std::fs::write(project.path().join("page.html"), source).expect("source");
        let span = SourceSpan::new("page.html", start, end).expect("span");
        SourceLocation::describe(project.path(), &span)
    }

    #[test]
    fn a_span_is_shown_as_file_line_and_column() {
        assert_eq!(shown("one\ntwo\nthree\n", 8, 13), "page.html:3:1");
        assert_eq!(shown("one\ntwo\nthree\n", 10, 13), "page.html:3:3");
    }

    #[test]
    fn a_column_counts_characters() {
        assert_eq!(shown("\u{e9}\u{e9}x\n", 4, 5), "page.html:1:3");
    }

    #[test]
    fn a_span_at_the_end_of_the_file_keeps_its_place() {
        assert_eq!(shown("one\ntwo", 7, 7), "page.html:2:4");
    }

    #[test]
    fn a_whole_file_is_shown_by_name() {
        assert_eq!(shown("one\n", 0, 0), "page.html");
    }

    #[test]
    fn a_span_after_the_end_of_the_file_is_shown_by_name() {
        assert_eq!(shown("one\n", 40, 41), "page.html");
    }

    #[test]
    fn a_missing_file_is_shown_by_name() {
        let project = tempfile::tempdir().expect("project");
        let span = SourceSpan::new("gone.html", 4, 5).expect("span");
        assert_eq!(SourceLocation::describe(project.path(), &span), "gone.html");
    }
}
