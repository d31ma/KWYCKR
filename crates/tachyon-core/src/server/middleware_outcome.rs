use axum::body::Body;
use axum::http::Response;

pub(crate) enum MiddlewareOutcome {
    Continue,
    Respond(Response<Body>),
}
