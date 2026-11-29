use super::backend_forwarder::BackendForwarder;
use crate::internal_headers::InternalHeaders;
use axum::body::Body;
use axum::http::header::{HeaderName, HeaderValue};
use axum::http::{HeaderMap, Method, Request, Response, Uri};
use dyckr_serve::after_decision::AfterDecision;
use dyckr_serve::backend_call_names::BackendCallNames;
use dyckr_serve::middleware_outcome::MiddlewareOutcome;

#[derive(Clone, Debug)]
pub(crate) struct FrontendMiddleware {
    forwarder: Option<BackendForwarder>,
}

impl FrontendMiddleware {
    pub(crate) fn new(forwarder: &BackendForwarder, present: bool) -> Self {
        Self {
            forwarder: present.then(|| forwarder.clone()),
        }
    }

    pub(crate) fn asked(request: &Request<Body>) -> (Method, Uri, HeaderMap) {
        (
            request.method().clone(),
            request.uri().clone(),
            request.headers().clone(),
        )
    }

    pub(crate) async fn before(&self, asked: &(Method, Uri, HeaderMap)) -> MiddlewareOutcome {
        Self::before_with(self.forwarder.as_ref(), asked).await
    }

    pub(crate) async fn after(
        &self,
        asked: &(Method, Uri, HeaderMap),
        response: Response<Body>,
    ) -> Response<Body> {
        Self::after_with(self.forwarder.as_ref(), asked, response).await
    }

    async fn before_with(
        forwarder: Option<&BackendForwarder>,
        asked: &(Method, Uri, HeaderMap),
    ) -> MiddlewareOutcome {
        let Some(forwarder) = forwarder else {
            return MiddlewareOutcome::Continue;
        };
        let (request, internal) = Self::call(asked, BackendCallNames::MIDDLEWARE_BEFORE);
        let answer = forwarder.call(request, internal).await;
        Self::before_outcome(answer)
    }

    fn before_outcome(answer: Option<Response<Body>>) -> MiddlewareOutcome {
        match answer {
            Some(response) if Self::marker(&response) == Some(BackendCallNames::RESPOND) => {
                MiddlewareOutcome::Respond(Self::without_marker(response))
            }
            _ => MiddlewareOutcome::Continue,
        }
    }

    async fn after_with(
        forwarder: Option<&BackendForwarder>,
        asked: &(Method, Uri, HeaderMap),
        response: Response<Body>,
    ) -> Response<Body> {
        let Some(forwarder) = forwarder else {
            return response;
        };
        let (request, mut internal) = Self::call(asked, BackendCallNames::MIDDLEWARE_AFTER);
        Self::add_answered(&mut internal, &response);
        let answer = forwarder.call(request, internal).await;
        let decision = Self::after_decision(answer);
        decision.apply(response)
    }

    fn after_decision(answer: Option<Response<Body>>) -> AfterDecision {
        let Some(response) = answer else {
            return AfterDecision::keep();
        };
        let marker = Self::marker(&response).map(String::from);
        Self::decision_for(marker.as_deref(), response)
    }

    fn decision_for(marker: Option<&str>, response: Response<Body>) -> AfterDecision {
        match marker {
            Some(BackendCallNames::REPLACE) => {
                AfterDecision::Replace(Self::without_marker(response))
            }
            Some(BackendCallNames::ADD_HEADERS) => {
                AfterDecision::AddHeaders(Self::header_list(&response))
            }
            _ => AfterDecision::keep(),
        }
    }

    fn header_list(response: &Response<Body>) -> Vec<(HeaderName, HeaderValue)> {
        let list = response
            .headers()
            .get(InternalHeaders::HEADER_LIST)
            .map(HeaderValue::as_bytes)
            .unwrap_or_default();
        let pairs: Vec<(String, String)> = serde_json::from_slice(list).unwrap_or_default();
        pairs.into_iter().filter_map(Self::header_pair).collect()
    }

    fn header_pair((name, value): (String, String)) -> Option<(HeaderName, HeaderValue)> {
        let name = HeaderName::try_from(name).ok()?;
        let value = HeaderValue::try_from(value).ok()?;
        Some((name, value))
    }

    fn add_answered(internal: &mut HeaderMap, response: &Response<Body>) {
        let status = HeaderValue::from(response.status().as_u16());
        internal.insert(InternalHeaders::STATUS, status);
        for (name, value) in response.headers() {
            Self::add_answered_header(internal, name, value);
        }
    }

    fn add_answered_header(internal: &mut HeaderMap, name: &HeaderName, value: &HeaderValue) {
        let prefixed = format!("{}{name}", InternalHeaders::RESPONSE_PREFIX);
        let Ok(prefixed) = HeaderName::try_from(prefixed) else {
            return;
        };
        internal.append(prefixed, value.clone());
    }

    fn call(asked: &(Method, Uri, HeaderMap), call: &'static str) -> (Request<Body>, HeaderMap) {
        let (method, uri, headers) = asked;
        let mut request = Request::new(Body::empty());
        *request.method_mut() = method.clone();
        *request.uri_mut() = uri.clone();
        *request.headers_mut() = headers.clone();
        let mut internal = InternalHeaders::hidden_framing(request.headers_mut());
        internal.insert(
            InternalHeaders::BACKEND_CALL,
            HeaderValue::from_static(call),
        );
        (request, internal)
    }

    fn marker(response: &Response<Body>) -> Option<&str> {
        response
            .headers()
            .get(InternalHeaders::BACKEND_CALL)
            .and_then(|value| value.to_str().ok())
    }

    fn without_marker(mut response: Response<Body>) -> Response<Body> {
        response.headers_mut().remove(InternalHeaders::BACKEND_CALL);
        response
    }
}
