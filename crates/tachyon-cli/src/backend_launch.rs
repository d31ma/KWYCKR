use kwyckr_cli::AddressArgs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tachyon_core::ServerKind;

#[derive(Clone, Debug)]
pub(crate) struct BackendLaunch {
    executable: PathBuf,
    kind: ServerKind,
    endpoint: Vec<String>,
}

impl BackendLaunch {
    const PRODUCTION_FLAG: &'static str = "--production";
    const HOST_FLAG: &'static str = "--host";
    const PORT_FLAG: &'static str = "--port";
    const NON_LOOPBACK_FLAG: &'static str = "--allow-non-loopback";
    const PROFILE_FLAG: &'static str = "--profile";
    const PROFILE_SEPARATOR: &'static str = ",";

    pub(crate) const fn new(executable: PathBuf, kind: ServerKind) -> Self {
        Self {
            executable,
            kind,
            endpoint: Vec::new(),
        }
    }

    pub(crate) const fn development(executable: PathBuf) -> Self {
        Self::new(executable, ServerKind::Development)
    }

    pub(crate) fn with_address(mut self, address: &AddressArgs) -> Self {
        self.endpoint = [
            Self::host_arguments(address.host.as_deref()),
            Self::port_arguments(address.port),
            Self::permission_arguments(address.allow_non_loopback),
            Self::profile_arguments(&address.profile),
        ]
        .concat();
        self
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
            .args(&self.endpoint)
            .args(self.kind_flags());
        command
    }

    fn kind_flags(&self) -> &'static [&'static str] {
        if self.kind == ServerKind::Production {
            return &[Self::PRODUCTION_FLAG];
        }
        &[]
    }

    fn host_arguments(host: Option<&str>) -> Vec<String> {
        match host {
            Some(host) => vec![String::from(Self::HOST_FLAG), String::from(host)],
            None => Vec::new(),
        }
    }

    fn port_arguments(port: Option<u16>) -> Vec<String> {
        match port {
            Some(port) => vec![String::from(Self::PORT_FLAG), port.to_string()],
            None => Vec::new(),
        }
    }

    fn permission_arguments(allowed: bool) -> Vec<String> {
        if allowed {
            return vec![String::from(Self::NON_LOOPBACK_FLAG)];
        }
        Vec::new()
    }

    fn profile_arguments(profiles: &[String]) -> Vec<String> {
        if profiles.is_empty() {
            return Vec::new();
        }
        vec![
            String::from(Self::PROFILE_FLAG),
            profiles.join(Self::PROFILE_SEPARATOR),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::BackendLaunch;
    use kwyckr_cli::AddressArgs;
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};

    fn arguments(launch: &BackendLaunch) -> Vec<String> {
        launch
            .command(Path::new("app"))
            .get_args()
            .map(OsStr::to_string_lossy)
            .map(String::from)
            .collect()
    }

    #[test]
    fn the_backend_gets_the_host_port_permission_and_profiles_from_the_command_line() {
        let address = AddressArgs {
            host: Some(String::from("0.0.0.0")),
            port: Some(0),
            allow_non_loopback: true,
            profile: vec![String::from("lambda"), String::from("local")],
        };
        let launch = BackendLaunch::development(PathBuf::from("ty")).with_address(&address);
        assert_eq!(
            arguments(&launch),
            [
                "serve",
                "--backend",
                "app",
                "--host",
                "0.0.0.0",
                "--port",
                "0",
                "--allow-non-loopback",
                "--profile",
                "lambda,local"
            ]
        );
    }

    #[test]
    fn the_backend_gets_no_endpoint_when_the_command_line_has_none() {
        let address = AddressArgs {
            host: None,
            port: None,
            allow_non_loopback: false,
            profile: Vec::new(),
        };
        let kind = BackendLaunch::kind(true);
        let launch = BackendLaunch::new(PathBuf::from("ty"), kind).with_address(&address);
        assert_eq!(
            arguments(&launch),
            ["serve", "--backend", "app", "--production"]
        );
    }
}
