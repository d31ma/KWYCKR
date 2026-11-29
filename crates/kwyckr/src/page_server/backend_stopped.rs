use std::process::ExitStatus;

#[derive(Debug)]
pub struct BackendStopped {
    pub status: Option<ExitStatus>,
    pub problem: Option<String>,
}
