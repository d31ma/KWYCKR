use super::BackendSwitch;
use super::backend_target::BackendTarget;
use crate::backend_secret::BackendSecret;
use crate::internal_headers::InternalHeaders;
use axum::body::Body;
use axum::http::header::{CONNECTION, CONTENT_TYPE, DATE, TRANSFER_ENCODING, UPGRADE};
use axum::http::{HeaderMap, HeaderValue, Request, Response, StatusCode};
use hyper::client::conn::http1::{self, SendRequest};
use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use std::sync::Arc;
use tokio::net::TcpStream;

#[derive(Clone, Debug)]
pub(crate) struct BackendForwarder {
    switch: BackendSwitch,
}

impl BackendForwarder {
    pub(crate) const UNAVAILABLE: &'static str =
        "The backend is not answering. Tachyon is starting it again; try again in a moment.\n";
    const PLAIN_TEXT: &'static str = "text/plain; charset=utf-8";
    const KEEP_ALIVE: axum::http::HeaderName = axum::http::HeaderName::from_static("keep-alive");

    pub(crate) fn new(port: u16, secret: BackendSecret) -> Self {
        let switch = BackendSwitch::pointing_to(BackendTarget::new(port, secret));
        Self { switch }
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
        answer.unwrap_or_else(Self::unavailable)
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
        let mut sender = Self::connect(target).await?;
        let response = sender.send_request(request).await.ok()?;
        Some(Self::without_wire_headers(response.map(Body::new)))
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
        let mut sender = Self::connect(target).await?;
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
        let stream = TcpStream::connect(target.address).await.ok()?;
        let (sender, connection) = http1::handshake(TokioIo::new(stream)).await.ok()?;
        tokio::spawn(connection.with_upgrades());
        Some(sender)
    }

    fn unavailable() -> Response<Body> {
        let mut response = Response::new(Body::from(Self::UNAVAILABLE));
        *response.status_mut() = StatusCode::BAD_GATEWAY;
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(Self::PLAIN_TEXT));
        response
    }
}
