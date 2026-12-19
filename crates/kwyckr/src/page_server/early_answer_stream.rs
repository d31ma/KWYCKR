use std::io::{Error, ErrorKind, IoSlice, Result};
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

pub(crate) struct EarlyAnswerStream {
    stream: TcpStream,
    body_refused: bool,
}

impl EarlyAnswerStream {
    const CLOSED_BY_PEER: [ErrorKind; 3] = [
        ErrorKind::BrokenPipe,
        ErrorKind::ConnectionReset,
        ErrorKind::ConnectionAborted,
    ];

    pub(crate) const fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            body_refused: false,
        }
    }

    fn accepted(&mut self, written: Poll<Result<usize>>, offered: usize) -> Poll<Result<usize>> {
        match written {
            Poll::Ready(Err(error)) => Poll::Ready(self.discarded(error, offered)),
            other => other,
        }
    }

    fn discarded(&mut self, error: Error, offered: usize) -> Result<usize> {
        if !Self::CLOSED_BY_PEER.contains(&error.kind()) {
            return Err(error);
        }
        self.body_refused = true;
        Ok(offered)
    }
}

impl AsyncRead for EarlyAnswerStream {
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_read(context, buffer)
    }
}

impl AsyncWrite for EarlyAnswerStream {
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<Result<usize>> {
        let this = self.get_mut();
        if this.body_refused {
            return Poll::Ready(Ok(bytes.len()));
        }
        let written = Pin::new(&mut this.stream).poll_write(context, bytes);
        this.accepted(written, bytes.len())
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        slices: &[IoSlice<'_>],
    ) -> Poll<Result<usize>> {
        let this = self.get_mut();
        let offered = slices.iter().map(|slice| slice.len()).sum();
        if this.body_refused {
            return Poll::Ready(Ok(offered));
        }
        let written = Pin::new(&mut this.stream).poll_write_vectored(context, slices);
        this.accepted(written, offered)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_flush(context)
    }

    fn poll_shutdown(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_shutdown(context)
    }
}
