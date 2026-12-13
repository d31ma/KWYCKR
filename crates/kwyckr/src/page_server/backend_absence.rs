use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, Response, StatusCode};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendAbsence {
    Missing { hint: String },
}

impl BackendAbsence {
    pub(crate) const MISSING: &'static str = "No backend is linked to this frontend.";
    const PLAIN_TEXT: &'static str = "text/plain; charset=utf-8";

    pub(crate) fn answer(&self) -> Response<Body> {
        let Self::Missing { hint } = self;
        let mut response = Response::new(Body::from(format!("{}\n{hint}\n", Self::MISSING)));
        *response.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(Self::PLAIN_TEXT));
        response
    }
}
