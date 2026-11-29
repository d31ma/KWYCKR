use std::time::Duration;

pub(crate) enum LocalEnd {
    Stop(Duration),
    Ended(String),
}
