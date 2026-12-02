use crate::environment_value::EnvironmentValue;
use crate::serving_policy::ServingPolicy;
use dyckr_cli::utils::ProductOutput;
use kwyckr::DevServerOptions;
use std::ffi::OsString;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

pub struct DevOptions<'a> {
    pub host: IpAddr,
    pub port: u16,
    pub allow_non_loopback: bool,
    pub output: &'a Path,
    pub policy: ServingPolicy,
}

impl DevOptions<'_> {
    const CHECK_PROJECT: &'static str = "--check-project";
    const DIST_PATH: &'static str = "TAC_DIST_PATH";
    const DEFAULT_OUTPUT: &'static str = "dist/web";

    #[must_use]
    pub fn default_output(out_dir: Option<PathBuf>) -> PathBuf {
        out_dir
            .or_else(|| EnvironmentValue::path(Self::DIST_PATH))
            .unwrap_or_else(|| PathBuf::from(Self::DEFAULT_OUTPUT))
    }

    #[must_use]
    pub fn server_options(&self) -> DevServerOptions {
        DevServerOptions {
            host: self.host,
            port: self.port,
            allow_non_loopback: self.allow_non_loopback,
            output_directory: self.output.to_path_buf(),
            watch: self.policy.watch,
            build: self.policy.build,
            restart_executable: self.restart_executable(),
            native: None,
            restart_check_arguments: Self::check_arguments(),
            progress_output: ProductOutput::writer,
        }
    }

    fn restart_executable(&self) -> Option<PathBuf> {
        self.policy
            .self_restart
            .then(std::env::current_exe)
            .and_then(Result::ok)
    }

    fn check_arguments() -> Vec<OsString> {
        std::env::args_os()
            .skip(1)
            .chain([OsString::from(Self::CHECK_PROJECT)])
            .collect()
    }
}
