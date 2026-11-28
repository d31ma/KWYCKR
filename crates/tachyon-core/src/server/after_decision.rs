use super::ServerResponse;
use axum::body::Body;
use axum::http::Response;
use axum::http::header::{HeaderName, HeaderValue};
use tachyon_contracts::HandlerResponse;

pub(in crate::server) enum AfterDecision {
    Replace(Response<Body>),
    AddHeaders(Vec<(HeaderName, HeaderValue)>),
}

impl AfterDecision {
    pub(in crate::server) fn from_decision(decision: HandlerResponse) -> Self {
        if decision.status != 204 {
            return Self::Replace(ServerResponse::from_handler(decision));
        }
        Self::AddHeaders(Self::headers_of(&decision))
    }

    pub(in crate::server) const fn keep() -> Self {
        Self::AddHeaders(Vec::new())
    }

    pub(in crate::server) fn apply(self, response: Response<Body>) -> Response<Body> {
        match self {
            Self::Replace(replacement) => replacement,
            Self::AddHeaders(headers) => Self::with_headers(response, headers),
        }
    }

    pub(in crate::server) fn with_headers(
        response: Response<Body>,
        headers: Vec<(HeaderName, HeaderValue)>,
    ) -> Response<Body> {
        let (mut parts, body) = response.into_parts();
        for (name, value) in headers {
            parts.headers.insert(name, value);
        }
        Response::from_parts(parts, body)
    }

    fn headers_of(decision: &HandlerResponse) -> Vec<(HeaderName, HeaderValue)> {
        decision
            .headers
            .iter()
            .filter(|(name, _)| !ServerResponse::is_framing_header(name))
            .filter_map(|(name, values)| {
                HeaderName::try_from(name.as_str())
                    .ok()
                    .map(|name| (name, values))
            })
            .flat_map(|(name, values)| {
                values.iter().filter_map(move |value| {
                    HeaderValue::from_str(value)
                        .ok()
                        .map(|value| (name.clone(), value))
                })
            })
            .collect()
    }
}
