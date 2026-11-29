use crate::split_server::SplitServer;
use tachyon_core::ErrorPageServer;

pub(crate) enum StartStep {
    Retry(Option<Box<ErrorPageServer>>),
    Serve(Box<SplitServer>),
    Stopped,
}
