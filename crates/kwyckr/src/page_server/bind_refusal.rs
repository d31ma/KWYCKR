use crate::Failure;
use yckr_diagnostics::Diagnostic;

pub struct BindRefusal;

impl BindRefusal {
    pub const CODE: u16 = 1302;
    pub const TEXT: &'static str = "Cannot bind the ";

    #[must_use]
    pub fn is(failure: &Failure) -> bool {
        Self::only_bind_refusals(failure.diagnostics())
    }

    fn only_bind_refusals(diagnostics: &[Diagnostic]) -> bool {
        diagnostics.iter().map(Self::names_a_bind).eq([true])
    }

    fn names_a_bind(diagnostic: &Diagnostic) -> bool {
        [
            diagnostic.code.number() == Self::CODE,
            diagnostic.message.starts_with(Self::TEXT),
        ] == [true, true]
    }
}
