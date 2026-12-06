use yckr_diagnostics::{DiagnosticCode, Product};

pub struct KwyckrCode;

impl KwyckrCode {
    #[must_use]
    pub fn from_number(number: u16) -> DiagnosticCode {
        Product::Kwyckr
            .code(number)
            .unwrap_or_else(|| unreachable!())
    }
}
