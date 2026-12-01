use kwyckr::ErrorPageServer;

pub enum StartStep<S> {
    Retry(Option<Box<ErrorPageServer>>),
    Serve(Box<S>),
    Stopped,
}
