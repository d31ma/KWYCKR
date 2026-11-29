use axum::body::Body;
use axum::http::Response;

pub(crate) enum ForwardAttempt {
    Answered(Response<Body>),
    Stale,
    Failed,
}
