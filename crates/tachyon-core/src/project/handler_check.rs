use crate::Failure;
use crate::handler::DeclaredHandler;
use cap_std::fs::Dir;
use std::sync::Arc;

pub trait HandlerCheck {
    fn check(&self, handler: &Arc<DeclaredHandler>, project: &Dir) -> Result<(), Failure>;
}
