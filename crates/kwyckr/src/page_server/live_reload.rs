use super::StaticFiles;
use axum::body::{Body, Bytes};
use axum::http::header::CONTENT_LENGTH;
use axum::http::response::Parts as ResponseParts;
use axum::http::{Response, StatusCode};
use dyckr_serve::server_response::ServerResponse;

pub(crate) struct LiveReload;

impl LiveReload {
    const MAX_DOCUMENT_BYTES: usize = 16 * 1024 * 1024;

    pub(crate) async fn static_answer(
        response: Option<Response<Body>>,
        script_tag: Option<&str>,
    ) -> Response<Body> {
        Self::answer_or_failure(response, script_tag).await
    }

    async fn answer_or_failure(
        response: Option<Response<Body>>,
        script_tag: Option<&str>,
    ) -> Response<Body> {
        match response {
            None => ServerResponse::text(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Cannot serve generated output.",
            ),
            Some(response) => Self::with_live_reload(response, script_tag).await,
        }
    }

    async fn with_live_reload(
        response: Response<Body>,
        script_tag: Option<&str>,
    ) -> Response<Body> {
        let html = StaticFiles::is_html_document(&response);
        let script_tag = script_tag.filter(|_| html);
        Self::inject_when_watched(script_tag, response).await
    }

    async fn inject_when_watched(
        script_tag: Option<&str>,
        response: Response<Body>,
    ) -> Response<Body> {
        let Some(script_tag) = script_tag else {
            return response;
        };
        Self::inject(response, script_tag).await
    }

    async fn inject(response: Response<Body>, script_tag: &str) -> Response<Body> {
        let (parts, body) = response.into_parts();
        let bytes = axum::body::to_bytes(body, Self::MAX_DOCUMENT_BYTES).await;
        Self::injected(parts, bytes, script_tag)
    }

    fn injected(
        parts: ResponseParts,
        bytes: Result<Bytes, axum::Error>,
        script_tag: &str,
    ) -> Response<Body> {
        match bytes {
            Err(_) => ServerResponse::text(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Generated document is too large to serve.",
            ),
            Ok(bytes) => Self::injected_document(parts, bytes, script_tag),
        }
    }

    fn injected_document(parts: ResponseParts, bytes: Bytes, script_tag: &str) -> Response<Body> {
        let injected = std::str::from_utf8(&bytes)
            .ok()
            .map(|document| StaticFiles::inject_live_reload(document, script_tag));
        Self::document_response(parts, bytes, injected)
    }

    fn document_response(
        mut parts: ResponseParts,
        bytes: Bytes,
        injected: Option<String>,
    ) -> Response<Body> {
        match injected {
            None => Response::from_parts(parts, Body::from(bytes)),
            Some(document) => {
                parts.headers.remove(CONTENT_LENGTH);
                Response::from_parts(parts, Body::from(document))
            }
        }
    }
}
