use super::edits::TextEdit;
use super::scan::SourceText;

pub(super) struct PlainScript {
    pub(super) fields: Vec<String>,
    pub(super) edit: TextEdit,
}

impl PlainScript {
    const HEADER: [&'static str; 3] = ["export", "default", "class"];
    const OLD_BASE: [&'static str; 2] = ["extends", "Tac"];
    const EXPORT: &'static str = "export";
    const REFUSED_WORDS: [&'static str; 20] = [
        "import",
        "require",
        "this",
        "super",
        "static",
        "function",
        "async",
        "await",
        "fetch",
        "XMLHttpRequest",
        "WebSocket",
        "EventSource",
        "window",
        "globalThis",
        "document",
        "navigator",
        "location",
        "history",
        "localStorage",
        "sessionStorage",
    ];

    pub(super) fn read(source: &str, class: &str) -> Option<Self> {
        let text = SourceText::read("js", source)?;
        let refused = Self::REFUSED_WORDS
            .iter()
            .any(|word| !text.code_words(word).is_empty());
        (!refused).then_some(())?;
        let start = text
            .next_code(0)
            .filter(|at| source[*at..].starts_with(Self::EXPORT))?;
        let open = (start..text.len()).find(|at| Self::is_byte(&text, *at, b'{'))?;
        Self::is_header(&source[start..open]).then_some(())?;
        let close = text.matching(open)?;
        text.next_code(close + 1).is_none().then_some(())?;
        Some(Self {
            fields: Self::fields(&text, open + 1, close)?,
            edit: TextEdit::replace(
                start,
                open,
                &format!(
                    "@Service()\n@Lifetime({{\"value\":\"prototype\"}})\nexport default class {class} "
                ),
            ),
        })
    }

    fn is_header(header: &str) -> bool {
        let words: Vec<&str> = header.split_whitespace().collect();
        let Some(rest) = words.strip_prefix(Self::HEADER.as_slice()) else {
            return false;
        };
        let name = rest.strip_suffix(Self::OLD_BASE.as_slice()).unwrap_or(rest);
        [name.len() < 2, !name.contains(&Self::OLD_BASE[0])] == [true, true]
    }

    fn fields(text: &SourceText<'_>, from: usize, close: usize) -> Option<Vec<String>> {
        let mut fields = Vec::new();
        let mut next = text.next_code(from).filter(|at| *at < close);
        while let Some(at) = next {
            let value = Self::value_start(text, at)?;
            fields.push(String::from(&text.source[at..text.word_end(at)]));
            next = Self::next_field(text, value, close)?;
        }
        (!fields.is_empty()).then_some(fields)
    }

    fn value_start(text: &SourceText<'_>, at: usize) -> Option<usize> {
        let named = [text.starts_word(at), text.bytes[at].is_ascii_alphabetic()] == [true, true];
        let equals = text
            .next_code(text.word_end(at))
            .filter(|equals| [named, text.bytes[*equals] == b'='] == [true, true])?;
        let after = text.bytes.get(equals + 1)?;
        (![b'=', b'>'].contains(after)).then_some(equals + 1)
    }

    fn next_field(text: &SourceText<'_>, value: usize, close: usize) -> Option<Option<usize>> {
        let mut end = value;
        loop {
            let next = text.next_code(end)?;
            let has_value = [end > value, Self::holds_text(&text.source[end..next])];
            if has_value.contains(&true) && Self::ends_value(text, end, next, close) {
                return Some(Some(next).filter(|next| *next < close));
            }
            (next < close).then_some(())?;
            end = Self::part_end(text, next)?;
        }
    }

    fn holds_text(gap: &str) -> bool {
        let written = gap.trim_start();
        ["'", "\"", "`"]
            .iter()
            .any(|quote| written.starts_with(quote))
    }

    fn part_end(text: &SourceText<'_>, at: usize) -> Option<usize> {
        let byte = text.bytes[at];
        let arrow = [byte == b'=', text.bytes.get(at + 1) == Some(&b'>')] == [true, true];
        (!arrow).then_some(())?;
        match byte {
            b'(' | b'[' | b'{' => text.matching(at).map(|close| close + 1),
            _ if text.starts_word(at) => Some(text.word_end(at)),
            _ => Some(at + 1),
        }
    }

    fn ends_value(text: &SourceText<'_>, end: usize, next: usize, close: usize) -> bool {
        let new_line = text.source[end..next].contains('\n');
        let starts_name = [new_line, text.starts_word(next)] == [true, true];
        [text.bytes[end - 1] == b';', starts_name, next == close].contains(&true)
    }

    fn is_byte(text: &SourceText<'_>, at: usize, byte: u8) -> bool {
        [text.is_code(at), text.bytes[at] == byte] == [true, true]
    }
}
