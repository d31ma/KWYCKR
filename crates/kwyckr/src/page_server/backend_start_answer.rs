use crate::Failure;

pub(super) enum BackendStartAnswer {
    Ready(u16),
    Failed(Failure),
    Stopped,
}
