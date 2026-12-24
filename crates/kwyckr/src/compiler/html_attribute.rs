use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HtmlAttribute {
    pub(super) name: String,
    value: String,
}

impl HtmlAttribute {
    const LONGEST_NAME: usize = 64;
    const LONGEST_VALUE: usize = 256;
    const PLAIN_NAMES: [&'static str; 4] = ["class", "dir", "id", "translate"];
    const EVENT_PREFIX: &'static str = "on";
    const WORD_BREAK: char = '-';
    const SCRIPT_MARKS: [&'static str; 3] = ["javascript:", "vbscript:", "data:text/html"];
    const NAME_RULE: &'static str = "A name has at most 64 lowercase letters, digits and hyphens, starts with a letter, does not start with 'on', and holds a hyphen, such as w-theme or data-density. Only class, dir, id and translate need no hyphen. The language of a page is tac.metadata lang.";
    const VALUE_RULE: &'static str = "A value is text of at most 256 bytes, without control characters and without a script address such as javascript:.";

    pub(super) fn text(&self) -> String {
        format!(
            " {}=\"{}\"",
            self.name,
            yckr_core::html_escape::escape(&self.value)
        )
    }

    pub(super) fn problem(&self) -> Option<&'static str> {
        let rules = [
            (self.has_good_name(), Self::NAME_RULE),
            (self.has_good_value(), Self::VALUE_RULE),
        ];
        rules
            .into_iter()
            .find(|(passed, _)| !passed)
            .map(|(_, rule)| rule)
    }

    fn has_good_name(&self) -> bool {
        let checks = [
            self.name.len() <= Self::LONGEST_NAME,
            self.name
                .starts_with(|first: char| first.is_ascii_lowercase()),
            self.name.chars().all(Self::is_name_character),
            !self.name.starts_with(Self::EVENT_PREFIX),
            self.is_plain_or_hyphenated(),
        ];
        !checks.contains(&false)
    }

    fn is_name_character(character: char) -> bool {
        matches!(character, 'a'..='z' | '0'..='9' | Self::WORD_BREAK)
    }

    fn is_plain_or_hyphenated(&self) -> bool {
        self.name.contains(Self::WORD_BREAK) || Self::PLAIN_NAMES.contains(&self.name.as_str())
    }

    fn has_good_value(&self) -> bool {
        let checks = [
            self.value.len() <= Self::LONGEST_VALUE,
            !self.value.contains(char::is_control),
            !self.holds_script(),
        ];
        !checks.contains(&false)
    }

    fn holds_script(&self) -> bool {
        let folded: String = self.value.to_lowercase().split_whitespace().collect();
        Self::SCRIPT_MARKS.iter().any(|mark| folded.contains(mark))
    }
}
