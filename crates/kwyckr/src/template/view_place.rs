use super::TemplateProgram;
use super::model::SourceRange;

#[derive(Clone, Copy)]
pub(super) struct ViewPlace<'a> {
    pub(super) program: &'a TemplateProgram,
    pub(super) range: SourceRange,
}

impl ViewPlace<'_> {
    const FIRST_LINE: usize = 1;

    pub(super) fn word(&self, path: &str, word: &str) -> SourceRange {
        let path_end = self.find(path).map(|start| start + path.len() - word.len());
        let start = path_end.or_else(|| self.find(word));
        start.map_or(self.range, |start| SourceRange {
            start,
            end: start + word.len(),
        })
    }

    pub(super) fn line(&self, offset: usize) -> usize {
        let before = self.program.source.get(..offset).unwrap_or_default();
        Self::FIRST_LINE + before.matches('\n').count()
    }

    fn find(&self, text: &str) -> Option<usize> {
        let written = self.program.source.get(self.range.start..self.range.end)?;
        written
            .match_indices(text)
            .map(|(at, _)| at)
            .find(|at| Self::is_whole(written, *at, text.len()))
            .map(|at| self.range.start + at)
    }

    fn is_whole(written: &str, at: usize, length: usize) -> bool {
        let before = written[..at].chars().next_back();
        let after = written[at + length..].chars().next();
        ![before, after]
            .into_iter()
            .flatten()
            .any(|letter| letter.is_alphanumeric() || letter == '_')
    }
}
