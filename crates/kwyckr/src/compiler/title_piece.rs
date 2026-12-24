use serde_json::Value;

pub(super) enum TitlePiece<'a> {
    Text(String),
    Name(&'a str),
}

impl<'a> TitlePiece<'a> {
    const OPEN: char = '{';
    const CLOSE: char = '}';
    const NAME_MARKS: [char; 2] = ['_', '-'];

    pub(super) fn read(title: &'a str) -> Vec<Self> {
        let (before, rest) = title.split_once(Self::OPEN).unwrap_or((title, ""));
        let chunks = title.contains(Self::OPEN).then(|| rest.split(Self::OPEN));
        let named = chunks.into_iter().flatten().flat_map(Self::chunk);
        std::iter::once(Self::Text(String::from(before)))
            .chain(named)
            .filter(|piece| !piece.is_empty())
            .collect()
    }

    fn chunk(chunk: &'a str) -> Vec<Self> {
        chunk
            .split_once(Self::CLOSE)
            .filter(|(name, _)| Self::is_name(name))
            .map_or_else(
                || vec![Self::Text(format!("{}{chunk}", Self::OPEN))],
                |(name, after)| vec![Self::Name(name), Self::Text(String::from(after))],
            )
    }

    fn is_name(text: &str) -> bool {
        let mut letters = text.chars();
        !text.is_empty()
            && letters
                .all(|letter| letter.is_ascii_alphanumeric() || Self::NAME_MARKS.contains(&letter))
    }

    fn is_empty(&self) -> bool {
        matches!(self, Self::Text(text) if text.is_empty())
    }

    pub(super) fn name(&self) -> Option<&'a str> {
        match self {
            Self::Text(_) => None,
            Self::Name(name) => Some(name),
        }
    }

    pub(super) fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Name(name) => name,
        }
    }

    pub(super) fn part(&self, names: &[&str]) -> Value {
        match self {
            Self::Text(text) => Value::from(text.as_str()),
            Self::Name(name) => Value::from(
                names
                    .iter()
                    .rev()
                    .position(|segment| Self::fills(segment, name)),
            ),
        }
    }

    pub(super) fn fills(segment: &str, name: &str) -> bool {
        segment.strip_prefix('_') == Some(name)
    }
}
