use crate::KwyckrCode;
use yckr_diagnostics::DiagnosticCode;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NativeViewError {
    UnknownService { component: String, service: String },
    UnknownViewMethod { service: String, method: String },
    MissingWebContent { component: String },
    InvalidDocument { reason: String },
    UnknownEventMethod { node: String, method: String },
}

impl NativeViewError {
    pub const UNKNOWN_SERVICE_CODE: u16 = 1412;
    pub const UNKNOWN_VIEW_METHOD_CODE: u16 = 1413;
    pub const MISSING_WEB_CONTENT_CODE: u16 = 1414;
    pub const INVALID_DOCUMENT_CODE: u16 = 1415;
    pub const UNKNOWN_EVENT_METHOD_CODE: u16 = 1416;

    #[must_use]
    pub fn code(&self) -> DiagnosticCode {
        KwyckrCode::from_number(self.number())
    }

    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::UnknownService { component, service } => format!(
                "Component `{component}` shows a native view from service `{service}`, but no such service exists."
            ),
            Self::UnknownViewMethod { service, method } => format!(
                "Service `{service}` has no view method `{method}` that takes a native view builder."
            ),
            Self::MissingWebContent { component } => format!(
                "Component `{component}` has a `<native-view>` with no content; add the HTML that targets without a native toolkit show."
            ),
            Self::InvalidDocument { reason } => {
                format!("The native view document is not valid: {reason}.")
            }
            Self::UnknownEventMethod { node, method } => format!(
                "Native view node `{node}` names event method `{method}`, but the service has no such method."
            ),
        }
    }

    fn number(&self) -> u16 {
        match self {
            Self::UnknownService { .. } => Self::UNKNOWN_SERVICE_CODE,
            Self::UnknownViewMethod { .. } => Self::UNKNOWN_VIEW_METHOD_CODE,
            Self::MissingWebContent { .. } => Self::MISSING_WEB_CONTENT_CODE,
            Self::InvalidDocument { .. } => Self::INVALID_DOCUMENT_CODE,
            Self::UnknownEventMethod { .. } => Self::UNKNOWN_EVENT_METHOD_CODE,
        }
    }
}
