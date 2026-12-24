#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum FixedPiece {
    Text(String),
    Inline(String),
    Block(String),
    OpenText,
    OpenPart,
}

impl FixedPiece {
    pub(super) fn html(&self) -> &str {
        match self {
            Self::Text(html) | Self::Inline(html) | Self::Block(html) => html,
            Self::OpenText | Self::OpenPart => "",
        }
    }

    pub(super) const fn is_block(&self) -> bool {
        matches!(self, Self::Block(_))
    }

    pub(super) const fn is_open(&self) -> bool {
        matches!(self, Self::OpenText | Self::OpenPart)
    }

    pub(super) fn is_direct_text(&self) -> bool {
        match self {
            Self::Text(text) => !text.trim().is_empty(),
            Self::OpenText => true,
            _ => false,
        }
    }

    pub(super) fn may_show_text(&self) -> bool {
        self.is_open() || !self.html().trim().is_empty()
    }
}
