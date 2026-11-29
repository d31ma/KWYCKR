use std::path::{Path, PathBuf};
use std::process::Command;
use tachyon_core::ServerKind;

#[derive(Clone, Debug)]
pub(crate) struct BackendLaunch {
    executable: PathBuf,
    kind: ServerKind,
}

impl BackendLaunch {
    const PRODUCTION_FLAG: &'static str = "--production";

    pub(crate) const fn new(executable: PathBuf, kind: ServerKind) -> Self {
        Self { executable, kind }
    }

    pub(crate) const fn development(executable: PathBuf) -> Self {
        Self::new(executable, ServerKind::Development)
    }

    pub(crate) const fn kind(production: bool) -> ServerKind {
        if production {
            return ServerKind::Production;
        }
        ServerKind::Development
    }

    pub(crate) fn command(&self, root: &Path) -> Command {
        let mut command = Command::new(&self.executable);
        command
            .args(["serve", "--backend"])
            .arg(root)
            .args(self.kind_flags());
        command
    }

    fn kind_flags(&self) -> &'static [&'static str] {
        if self.kind == ServerKind::Production {
            return &[Self::PRODUCTION_FLAG];
        }
        &[]
    }
}
