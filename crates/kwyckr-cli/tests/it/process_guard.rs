use std::process::{Child, Command, Stdio};

pub(crate) struct ProcessGuard {
    watcher: Child,
}

impl ProcessGuard {
    const SHELL: &'static str = "/bin/sh";
    const WAIT_THEN_STOP: &'static str = "read -r _; kill -TERM \"$1\"";

    pub(crate) fn watch(pid: u32) -> std::io::Result<Self> {
        let watcher = Command::new(Self::SHELL)
            .args(["-c", Self::WAIT_THEN_STOP, Self::SHELL, &pid.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self { watcher })
    }
}

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        let _killed = self.watcher.kill();
        let input = self.watcher.stdin.take();
        let _ended = self.watcher.wait();
        drop(input);
    }
}
