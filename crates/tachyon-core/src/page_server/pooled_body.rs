use super::backend_pool::BackendPool;
use axum::body::{Body, Bytes};
use hyper::body::{Body as HttpBody, Frame, Incoming, SizeHint};
use hyper::client::conn::http1::SendRequest;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

type Polled = Poll<Option<Result<Frame<Bytes>, hyper::Error>>>;

pub(crate) struct PooledBody {
    inner: Incoming,
    giveback: Option<(SendRequest<Body>, Arc<BackendPool>)>,
}

impl PooledBody {
    pub(crate) fn new(inner: Incoming, sender: SendRequest<Body>, pool: Arc<BackendPool>) -> Self {
        let mut body = Self {
            inner,
            giveback: Some((sender, pool)),
        };
        let at_end = body.inner.is_end_stream();
        body.give_back_when(at_end);
        body
    }

    fn give_back_when(&mut self, finished: bool) {
        let Some((sender, pool)) = self.giveback.take_if(|_| finished) else {
            return;
        };
        pool.give_back(sender);
    }

    fn finished(polled: &Polled, at_end: bool) -> bool {
        match polled {
            Poll::Ready(None) => true,
            Poll::Ready(Some(Ok(_))) => at_end,
            _ => false,
        }
    }
}

impl HttpBody for PooledBody {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(self: Pin<&mut Self>, context: &mut Context<'_>) -> Polled {
        let body = self.get_mut();
        let polled = Pin::new(&mut body.inner).poll_frame(context);
        let finished = Self::finished(&polled, body.inner.is_end_stream());
        body.give_back_when(finished);
        polled
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}
