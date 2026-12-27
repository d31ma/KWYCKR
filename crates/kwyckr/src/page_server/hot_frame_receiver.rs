use super::hot_frame::HotFrame;
use super::page_version::PageVersion;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

pub(crate) struct HotFrameReceiver {
    frames: Receiver<HotFrame>,
    page: PageVersion,
}

impl HotFrameReceiver {
    pub(crate) const fn new(frames: Receiver<HotFrame>, page: PageVersion) -> Self {
        Self { frames, page }
    }

    pub(crate) const fn page(&self) -> &PageVersion {
        &self.page
    }

    pub(crate) async fn receive(&mut self) -> Result<String, RecvError> {
        self.next_frame().await.map(HotFrame::into_text)
    }

    async fn next_frame(&mut self) -> Result<HotFrame, RecvError> {
        let mut frame = self.frames.recv().await;
        while self.is_shown(&frame) {
            frame = self.frames.recv().await;
        }
        frame
    }

    fn is_shown(&self, frame: &Result<HotFrame, RecvError>) -> bool {
        frame
            .as_ref()
            .is_ok_and(|frame| frame.is_shown_by(&self.page))
    }
}
