use super::BackendSwitch;
use super::backend_absence::BackendAbsence;
use super::backend_target::BackendTarget;
use super::early_answer_stream::EarlyAnswerStream;
use super::forward_attempt::ForwardAttempt;
use super::guard_refusal::GuardRefusal;
use super::pooled_body::PooledBody;
use super::replay_request::ReplayRequest;
use crate::backend_secret::BackendSecret;
use crate::internal_headers::InternalHeaders;
use axum::body::Body;
use axum::http::header::{CONNECTION, CONTENT_TYPE, DATE, TRANSFER_ENCODING, UPGRADE};
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response};
use hyper::body::{Body as HttpBody, Incoming};
use hyper::client::conn::http1::{self, SendRequest};
use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

#[derive(Clone, Debug)]
pub(crate) struct BackendForwarder {
    switch: BackendSwitch,
    absence: BackendAbsence,
}

impl BackendForwarder {
    const KEEP_ALIVE: axum::http::HeaderName = axum::http::HeaderName::from_static("keep-alive");
    const EVENT_STREAM: &'static str = "text/event-stream";
    const CLOSE: &'static str = "close";
    const CONNECT_WAIT: Duration = Duration::from_millis(500);

    pub(crate) fn with(target: Option<BackendTarget>, absence: BackendAbsence) -> Self {
        Self {
            switch: BackendSwitch::starting_with(target),
            absence,
        }
    }

    pub(crate) fn switch(&self) -> BackendSwitch {
        self.switch.clone()
    }

    pub(crate) async fn forward(&self, request: Request<Body>) -> Response<Body> {
        self.forward_with(request, HeaderMap::new()).await
    }

    pub(crate) async fn forward_shared_path(&self, request: Request<Body>) -> Response<Body> {
        let mut internal = HeaderMap::new();
        internal.insert(InternalHeaders::SHARED_PATH, HeaderValue::from_static("1"));
        self.forward_with(request, internal).await
    }

    async fn forward_with(&self, request: Request<Body>, internal: HeaderMap) -> Response<Body> {
        let target = self.switch.current();
        let answer = Self::forward_to(target, request, internal).await;
        let answer = GuardRefusal::screened(answer).await;
        answer.unwrap_or_else(|| self.absence.answer())
    }

    async fn forward_to(
        target: Option<Arc<BackendTarget>>,
        request: Request<Body>,
        internal: HeaderMap,
    ) -> Option<Response<Body>> {
        let target = target?;
        let request = Self::signed(&target, request, internal);
        Self::exchange(&target, request).await
    }

    pub(crate) async fn call(
        &self,
        request: Request<Body>,
        internal: HeaderMap,
    ) -> Option<Response<Body>> {
        let target = self.switch.current()?;
        let request = Self::signed(&target, request, internal);
        Self::plain(&target, request).await
    }

    fn signed(
        target: &BackendTarget,
        mut request: Request<Body>,
        internal: HeaderMap,
    ) -> Request<Body> {
        let headers = request.headers_mut();
        InternalHeaders::remove_from(headers);
        headers.extend(internal);
        headers.insert(BackendSecret::HEADER, target.secret.header_value());
        request
    }

    async fn exchange(target: &BackendTarget, request: Request<Body>) -> Option<Response<Body>> {
        if request.headers().contains_key(UPGRADE) {
            return Self::tunnel(target, request).await;
        }
        Self::plain(target, request).await
    }

    async fn plain(target: &BackendTarget, request: Request<Body>) -> Option<Response<Body>> {
        let request = Self::without_hop_headers(request);
        let replay = Self::replay_of(&request);
        let pooled = Self::pooled_for(target, replay.is_some());
        let attempt = Self::send(target, pooled, request).await;
        let response = Self::settled(target, attempt, replay).await?;
        Some(Self::without_wire_headers(response))
    }

    fn without_hop_headers(mut request: Request<Body>) -> Request<Body> {
        let hidden = InternalHeaders::hidden_hops(request.headers_mut());
        request.headers_mut().extend(hidden);
        request
    }

    fn replay_of(request: &Request<Body>) -> Option<ReplayRequest> {
        let safe = [Method::GET, Method::HEAD].contains(request.method());
        let empty = request.body().size_hint().exact() == Some(0);
        ([safe, empty] == [true, true]).then(|| ReplayRequest::copied(request))
    }

    fn pooled_for(target: &BackendTarget, replayable: bool) -> Option<SendRequest<Body>> {
        if !replayable {
            return None;
        }
        target.pool.checkout()
    }

    async fn send(
        target: &BackendTarget,
        pooled: Option<SendRequest<Body>>,
        request: Request<Body>,
    ) -> ForwardAttempt {
        match pooled {
            Some(sender) => Self::answer_on(target, sender, request, ForwardAttempt::Stale).await,
            None => Self::send_fresh(target, request).await,
        }
    }

    async fn send_fresh(target: &BackendTarget, request: Request<Body>) -> ForwardAttempt {
        let Some(sender) = Self::connect(target).await else {
            return ForwardAttempt::Failed;
        };
        Self::answer_on(target, sender, request, ForwardAttempt::Failed).await
    }

    async fn answer_on(
        target: &BackendTarget,
        mut sender: SendRequest<Body>,
        request: Request<Body>,
        on_error: ForwardAttempt,
    ) -> ForwardAttempt {
        match sender.send_request(request).await {
            Ok(response) => ForwardAttempt::Answered(Self::returning(target, sender, response)),
            Err(_) => on_error,
        }
    }

    async fn settled(
        target: &BackendTarget,
        attempt: ForwardAttempt,
        replay: Option<ReplayRequest>,
    ) -> Option<Response<Body>> {
        match attempt {
            ForwardAttempt::Answered(response) => Some(response),
            ForwardAttempt::Failed => None,
            ForwardAttempt::Stale => Self::retried(target, replay).await,
        }
    }

    async fn retried(
        target: &BackendTarget,
        replay: Option<ReplayRequest>,
    ) -> Option<Response<Body>> {
        let request = replay?.request();
        match Self::send_fresh(target, request).await {
            ForwardAttempt::Answered(response) => Some(response),
            ForwardAttempt::Stale | ForwardAttempt::Failed => None,
        }
    }

    fn returning(
        target: &BackendTarget,
        sender: SendRequest<Body>,
        response: Response<Incoming>,
    ) -> Response<Body> {
        if !Self::poolable(response.headers()) {
            return response.map(Body::new);
        }
        let pool = Arc::clone(&target.pool);
        response.map(|body| Body::new(PooledBody::new(body, sender, pool)))
    }

    fn poolable(headers: &HeaderMap) -> bool {
        [Self::is_event_stream(headers), Self::asks_to_close(headers)] == [false, false]
    }

    fn is_event_stream(headers: &HeaderMap) -> bool {
        headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with(Self::EVENT_STREAM))
    }

    fn asks_to_close(headers: &HeaderMap) -> bool {
        headers
            .get_all(CONNECTION)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .any(|value| value.to_ascii_lowercase().contains(Self::CLOSE))
    }

    fn without_wire_headers(mut response: Response<Body>) -> Response<Body> {
        let headers = response.headers_mut();
        for name in [DATE, TRANSFER_ENCODING, Self::KEEP_ALIVE] {
            headers.remove(name);
        }
        Self::without_appended_connection(headers);
        response
    }

    fn without_appended_connection(headers: &mut axum::http::HeaderMap) {
        let appended = headers.keys().last() == Some(&CONNECTION);
        if appended {
            headers.remove(CONNECTION);
        }
    }

    async fn tunnel(target: &BackendTarget, mut request: Request<Body>) -> Option<Response<Body>> {
        let client = hyper::upgrade::on(&mut request);
        let mut sender = Self::opened(Self::reach(target).await?).await?;
        let mut response = sender.send_request(request).await.ok()?;
        let backend = hyper::upgrade::on(&mut response);
        tokio::spawn(Self::splice(client, backend));
        Some(response.map(Body::new))
    }

    async fn splice(client: OnUpgrade, backend: OnUpgrade) {
        let Ok((client, backend)) = tokio::try_join!(client, backend) else {
            return;
        };
        let mut client = TokioIo::new(client);
        let mut backend = TokioIo::new(backend);
        let _copied = tokio::io::copy_bidirectional(&mut client, &mut backend).await;
    }

    async fn connect(target: &BackendTarget) -> Option<SendRequest<Body>> {
        let stream = Self::reach(target).await?;
        Self::opened(EarlyAnswerStream::new(stream)).await
    }

    async fn opened<S>(stream: S) -> Option<SendRequest<Body>>
    where
        S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let (sender, connection) = http1::handshake(TokioIo::new(stream)).await.ok()?;
        tokio::spawn(connection.with_upgrades());
        Some(sender)
    }

    async fn reach(target: &BackendTarget) -> Option<TcpStream> {
        let attempt = TcpStream::connect(target.address);
        let finished = tokio::time::timeout(Self::CONNECT_WAIT, attempt)
            .await
            .ok()?;
        finished.ok()
    }
}
