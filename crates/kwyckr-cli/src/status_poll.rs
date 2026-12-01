use crate::status_watch::StatusWatch;
use tokio::task::JoinHandle;

pub struct StatusPoll {
    task: JoinHandle<()>,
}

impl StatusPoll {
    #[must_use]
    pub fn start(watch: StatusWatch) -> Self {
        Self {
            task: tokio::spawn(watch.run()),
        }
    }
}

impl Drop for StatusPoll {
    fn drop(&mut self) {
        self.task.abort();
    }
}
