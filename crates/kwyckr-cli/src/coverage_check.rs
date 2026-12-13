#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverageCheck {
    Required,
    Skipped,
}

impl CoverageCheck {
    #[must_use]
    pub const fn chosen(allow_untested: bool) -> Self {
        Self::from_flag(allow_untested)
    }

    const fn from_flag(allow_untested: bool) -> Self {
        if allow_untested {
            return Self::Skipped;
        }
        Self::Required
    }
}
