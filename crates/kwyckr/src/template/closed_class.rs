pub(super) struct ClosedClass;

impl ClosedClass {
    const KEYWORDS: [&'static str; 3] = ["class", "type", "struct"];
    const BASE_MARKS: [&'static str; 5] = [":", "<", "extends", "implements", "with "];
    const OTHER_SOURCES: [&'static str; 4] =
        ["inherit ", "include ", "partial class", "setmetatable"];

    pub(super) fn is_closed(extension: &str, source: &str, class: &str) -> bool {
        let shared = Self::OTHER_SOURCES.iter().any(|mark| source.contains(mark));
        !shared && Self::stands_alone(extension, source, class)
    }

    fn stands_alone(extension: &str, source: &str, class: &str) -> bool {
        match extension {
            "lua" => source.contains(&format!("{class} = ")),
            "py" => Self::header(source, class).is_some_and(Self::python_alone),
            _ => Self::header(source, class).is_some_and(Self::has_no_base),
        }
    }

    fn header<'a>(source: &'a str, class: &str) -> Option<&'a str> {
        let declared = Self::KEYWORDS
            .iter()
            .find_map(|keyword| Self::after(source, &format!("{keyword} {class}")))?;
        let whole = !declared.starts_with(|letter: char| letter.is_alphanumeric() || letter == '_');
        whole.then_some(declared)
    }

    fn after<'a>(source: &'a str, declaration: &str) -> Option<&'a str> {
        let start = source.find(declaration)?;
        Some(&source[start + declaration.len()..])
    }

    fn python_alone(header: &str) -> bool {
        [header.starts_with(':'), header.starts_with("():")].contains(&true)
    }

    fn has_no_base(header: &str) -> bool {
        let rest = Self::without_parameters(header.trim_start());
        let line = rest.split(['{', '=', '\n']).next().unwrap_or_default();
        !Self::BASE_MARKS.iter().any(|mark| line.contains(mark))
    }

    fn without_parameters(header: &str) -> &str {
        header
            .strip_prefix('(')
            .and_then(|parameters| parameters.split_once(')'))
            .map_or(header, |(_, rest)| rest)
    }
}
