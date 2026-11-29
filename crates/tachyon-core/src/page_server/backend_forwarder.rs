use crate::backend_secret::BackendSecret;
use crate::internal_headers::InternalHeaders;
use axum::body::Body;
use axum::http::header::{CONNECTION, CONTENT_TYPE, DATE, TRANSFER_ENCODING, UPGRADE};
use axum::http::{HeaderMap, HeaderValue, Request, Response, StatusCode};
use hyper::client::conn::http1::{self, SendRequest};
use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpStream;

#[derive(Clone, Debug)]
pub(crate) struct BackendForwarder {
    address: SocketAddr,
    secret: Arc<BackendSecret>,
}

impl BackendForwarder {
    pub(crate) const UNAVAILABLE: &'static str =
        "The backend is not answering. Tachyon is starting it again; try again in a moment.\n";
    const PLAIN_TEXT: &'static str = "text/plain; charset=utf-8";
    const KEEP_ALIVE: axum::http::HeaderName = axum::http::HeaderName::from_static("keep-alive");

    pub(crate) fn new(port: u16, secret: Arc<BackendSecret>) -> Self {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        Self { address, secret }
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
        let request = self.signed(request, internal);
        let answer = self.exchange(request).await;
        answer.unwrap_or_else(Self::unavailable)
    }

    pub(crate) async fn call(
        &self,
        request: Request<Body>,
        internal: HeaderMap,
    ) -> Option<Response<Body>> {
        let request = self.signed(request, internal);
        self.plain(request).await
    }

    fn signed(&self, mut request: Request<Body>, internal: HeaderMap) -> Request<Body> {
        let headers = request.headers_mut();
        InternalHeaders::remove_from(headers);
        headers.extend(internal);
        headers.insert(BackendSecret::HEADER, self.secret.header_value());
        request
    }

    async fn exchange(&self, request: Request<Body>) -> Option<Response<Body>> {
        if request.headers().contains_key(UPGRADE) {
            return self.tunnel(request).await;
        }
        self.plain(request).await
    }

    async fn plain(&self, request: Request<Body>) -> Option<Response<Body>> {
        let mut sender = self.connect().await?;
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

    async fn tunnel(&self, mut request: Request<Body>) -> Option<Response<Body>> {
        let client = hyper::upgrade::on(&mut request);
        let mut sender = self.connect().await?;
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

    async fn connect(&self) -> Option<SendRequest<Body>> {
        let stream = TcpStream::connect(self.address).await.ok()?;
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
