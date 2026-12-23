pub(super) struct CssProblem {
    pub(super) position: Option<usize>,
    pub(super) message: &'static str,
}

impl CssProblem {
    const LONGEST_RULE: usize = 80;

    pub(super) fn described(&self, source: &str) -> String {
        self.position.map_or_else(
            || self.message.to_owned(),
            |position| self.placed(source.split_at(position)),
        )
    }

    fn placed(&self, (before, rest): (&str, &str)) -> String {
        let line = before.matches('\n').count() + 1;
        let rule = Self::rule_text(rest);
        format!("line {line}, rule '{rule}': {}", self.message)
    }

    fn rule_text(source: &str) -> String {
        let header = source.split(['{', ';']).next().unwrap_or_default();
        let words: Vec<&str> = header.split_whitespace().collect();
        words.join(" ").chars().take(Self::LONGEST_RULE).collect()
    }
}
