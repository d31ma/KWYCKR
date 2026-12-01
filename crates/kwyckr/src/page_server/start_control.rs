use super::StartStop;
use std::process::ChildStdin;

pub(super) struct StartControl {
    stdin: Option<ChildStdin>,
    stop: StartStop,
}

impl StartControl {
    pub(super) const fn new(stdin: ChildStdin, stop: StartStop) -> Self {
        Self {
            stdin: Some(stdin),
            stop,
        }
    }

    pub(super) fn close_when_stopped(&mut self) {
        Self::close_if(self.stop.is_set(), &mut self.stdin);
    }

    fn close_if(stopped: bool, stdin: &mut Option<ChildStdin>) {
        if stopped {
            drop(stdin.take());
        }
    }

    pub(super) fn stopped(&self) -> bool {
        self.stop.is_set()
    }

    pub(super) fn into_stdin(self) -> Option<ChildStdin> {
        self.stdin
    }
}
