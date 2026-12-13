use axum::body::Body;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, Response, StatusCode};

pub(crate) struct GuardRefusal;

impl GuardRefusal {
    const OPENING: &'static str = "This server answers only the ";
    const ENDING: &'static str = " development server that started it.\n";
    const PLAIN_TEXT: &'static [u8] = b"text/plain";
    const LONGEST: usize = 256;

    pub(crate) async fn screened(answer: Option<Response<Body>>) -> Option<Response<Body>> {
        let response = answer?;
        Self::kept(response).await
    }

    async fn kept(response: Response<Body>) -> Option<Response<Body>> {
        if !Self::may_be_refusal(&response) {
            return Some(response);
        }
        Self::unless_refusal(response).await
    }

    fn may_be_refusal(response: &Response<Body>) -> bool {
        let forbidden = response.status() == StatusCode::FORBIDDEN;
        let plain = Self::is_plain_text(response.headers());
        let short = Self::is_short(response.headers());
        [forbidden, plain, short] == [true, true, true]
    }

    fn is_plain_text(headers: &HeaderMap) -> bool {
        headers
            .get(CONTENT_TYPE)
            .is_some_and(|value| value.as_bytes().starts_with(Self::PLAIN_TEXT))
    }

    fn is_short(headers: &HeaderMap) -> bool {
        headers
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<usize>().ok())
            .is_some_and(|length| length <= Self::LONGEST)
    }

    async fn unless_refusal(response: Response<Body>) -> Option<Response<Body>> {
        let (parts, body) = response.into_parts();
        let bytes = axum::body::to_bytes(body, Self::LONGEST).await.ok()?;
        let refused = Self::has_guard_words(&bytes);
        (!refused).then(|| Response::from_parts(parts, Body::from(bytes)))
    }

    fn has_guard_words(bytes: &[u8]) -> bool {
        let opens = bytes.starts_with(Self::OPENING.as_bytes());
        let ends = bytes.ends_with(Self::ENDING.as_bytes());
        [opens, ends] == [true, true]
    }
}
