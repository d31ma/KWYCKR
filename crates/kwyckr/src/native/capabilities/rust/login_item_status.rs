#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginItemStatus {
    Enabled,
    Disabled,
    RequiresApproval,
    Denied,
    Unsupported,
    Unavailable,
    Disposed,
}

impl LoginItemStatus {
    const ALL: [Self; 7] = [
        Self::Enabled,
        Self::Disabled,
        Self::RequiresApproval,
        Self::Denied,
        Self::Unsupported,
        Self::Unavailable,
        Self::Disposed,
    ];

    pub fn as_str(self) -> &'static str {
        self.spelling()
    }

    fn spelling(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::RequiresApproval => "requiresApproval",
            Self::Denied => "denied",
            Self::Unsupported => "unsupported",
            Self::Unavailable => "unavailable",
            Self::Disposed => "disposed",
        }
    }

    fn read(answer: &str) -> Self {
        let values = TacScanner::new(answer).object();
        tac_entry_text(&values, "status").map_or(Self::Unsupported, |status| Self::named(status))
    }

    fn named(status: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|known| known.spelling() == status)
            .unwrap_or(Self::Unavailable)
    }
}
