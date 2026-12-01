use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, Response, StatusCode};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendAbsence {
    Restarting,
    Missing { hint: String },
}

impl BackendAbsence {
    pub(crate) const RESTARTING: &'static str =
        "The backend is not answering. Tachyon is starting it again; try again in a moment.\n";
    const MISSING: &'static str = "No backend is linked to this frontend.";
    const PLAIN_TEXT: &'static str = "text/plain; charset=utf-8";

    pub(crate) fn answer(&self) -> Response<Body> {
        match self {
            Self::Restarting => {
                Self::plain(StatusCode::BAD_GATEWAY, String::from(Self::RESTARTING))
            }
            Self::Missing { hint } => Self::plain(
                StatusCode::SERVICE_UNAVAILABLE,
                format!("{}\n{hint}\n", Self::MISSING),
            ),
        }
    }

    fn plain(status: StatusCode, text: String) -> Response<Body> {
        let mut response = Response::new(Body::from(text));
        *response.status_mut() = status;
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(Self::PLAIN_TEXT));
        response
    }
}
