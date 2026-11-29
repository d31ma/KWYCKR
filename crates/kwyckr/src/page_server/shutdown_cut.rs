use axum::body::Body;
use axum::http::Response;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use futures_util::StreamExt as _;
use tokio_util::sync::CancellationToken;

pub(crate) struct ShutdownCut;

impl ShutdownCut {
    const EVENT_STREAM: &'static str = "text/event-stream";

    pub(crate) fn event_stream(
        response: Response<Body>,
        cancellation: &CancellationToken,
    ) -> Response<Body> {
        let open_stream = Self::is_open_event_stream(&response);
        Self::cut_when(open_stream, response, cancellation)
    }

    fn is_open_event_stream(response: &Response<Body>) -> bool {
        let headers = response.headers();
        let event_stream = headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with(Self::EVENT_STREAM));
        let open = !headers.contains_key(CONTENT_LENGTH);
        [event_stream, open] == [true, true]
    }

    fn cut_when(
        open_stream: bool,
        response: Response<Body>,
        cancellation: &CancellationToken,
    ) -> Response<Body> {
        if !open_stream {
            return response;
        }
        let (parts, body) = response.into_parts();
        let stopping = cancellation.clone().cancelled_owned();
        let stream = body.into_data_stream().take_until(stopping);
        Response::from_parts(parts, Body::from_stream(stream))
    }
}
