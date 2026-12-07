use crate::frontend_support::{FrontendProject, TestResult};
use crate::one_test_per_case::one_test_per_case;
use std::error::Error;
use std::process::Output;

struct ExposedServer;

impl ExposedServer {
    const PUBLIC_HOST: &'static str = "0.0.0.0";
    const HOST: &'static str = "--host";
    const PORT: &'static str = "--port";
    const ANY_PORT: &'static str = "0";
    const START: &'static str = "start";
    const BACKEND: &'static str = "--backend";
    const UNREACHABLE_BACKEND: &'static str = "http://127.0.0.1:9";
    const KEY_FILE: &'static str = "--key-file";
    const KEY_MODE: u32 = 0o600;
    const COMMANDS: [&'static str; 3] = ["serve", "start", "preview"];
    const EXPOSURE_CODE: &'static str = "KW1301";
    const EXPOSURE_MESSAGE: &'static str = "without explicit permission";

    fn start_link(project: &FrontendProject, command: &str) -> Result<Vec<String>, Box<dyn Error>> {
        if command != Self::START {
            return Ok(Vec::new());
        }
        let key = project.key_file(FrontendProject::VALID_KEY, Self::KEY_MODE)?;
        Ok(vec![
            String::from(Self::BACKEND),
            String::from(Self::UNREACHABLE_BACKEND),
            String::from(Self::KEY_FILE),
            key.to_string_lossy().into_owned(),
        ])
    }

    fn run(command: &str, extra: &[&str]) -> Result<Output, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let link = Self::start_link(&project, command)?;
        let mut arguments = vec![Self::HOST, Self::PUBLIC_HOST, Self::PORT, Self::ANY_PORT];
        arguments.extend(link.iter().map(String::as_str));
        arguments.extend_from_slice(extra);
        Ok(project.kwyckr(command, &arguments)?.output()?)
    }

    fn refusal(command: &str) -> Result<(bool, String), Box<dyn Error>> {
        let output = Self::run(command, &[])?;
        let message = String::from_utf8_lossy(&output.stderr).into_owned();
        Ok((output.status.success(), message))
    }
}

fn a_public_host_is_refused_without_permission(command: &str) {
    let refusal = ExposedServer::refusal(command);
    let (succeeded, message) = refusal.unwrap_or_else(|error| (true, error.to_string()));
    assert!(!succeeded, "{command}: {message}");
    assert!(
        message.contains(ExposedServer::EXPOSURE_CODE),
        "{command}: {message}"
    );
    assert!(
        message.contains(ExposedServer::EXPOSURE_MESSAGE),
        "{command}: {message}"
    );
}

one_test_per_case!(
    servers_refuse_a_non_loopback_host_without_explicit_permission,
    a_public_host_is_refused_without_permission,
    all ExposedServer::COMMANDS,
    [
        serve => "serve",
        start => "start",
        preview => "preview",
    ]
);

#[test]
fn a_permitted_public_start_passes_the_host_check_and_stops_on_the_missing_bundle() -> TestResult {
    let output = ExposedServer::run(
        ExposedServer::START,
        &["--allow-non-loopback", "--out-dir", "missing-bundle"],
    )?;
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{message}");
    assert!(!message.contains(ExposedServer::EXPOSURE_CODE), "{message}");
    assert!(!message.contains("YC1301"), "{message}");
    assert!(message.contains("KW1304"), "{message}");
    Ok(())
}
