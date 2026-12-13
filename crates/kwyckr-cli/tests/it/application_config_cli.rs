use crate::frontend_support::{FrontendProject, RunningProcess, TestResult};
use crate::one_test_per_case::one_test_per_case;
use std::error::Error;
use std::process::{Command, Output};
use std::time::Duration;

struct ConfiguredStart;

impl ConfiguredStart {
    const APPLICATION: &'static str = "server/application.json";
    const TEST_PROFILE: &'static str = "server/application.test.json";
    const ENV_FILE: &'static str = ".env";
    const PROFILE_OPTION: &'static str = "--profile";
    const HOST_VARIABLE: &'static str = "YON_HOST";
    const PORT_VARIABLE: &'static str = "YON_PORT";
    const PROFILE: &'static str = "test";
    const PARENT_VARIABLES: [&'static str; 10] = [
        "YON_PROFILE",
        "YON_HOST",
        "YON_HOSTNAME",
        "HOST",
        "YON_PORT",
        "PORT",
        "YON_DATASOURCE_URL",
        "YON_DATASOURCE_USERNAME",
        "YON_DATASOURCE_PASSWORD",
        "YON_REDIS_URL",
    ];
    const READY_AT: &'static str = "ready at ";
    const LOOPBACK_URL: &'static str = "ready at http://127.0.0.1:";
    const LOOPBACK: &'static str = "127.0.0.1";
    const ANY_PORT: &'static str = "0";
    const HOST: &'static str = "--host";
    const PORT: &'static str = "--port";
    const LOOPBACK_FILE: &'static str = r#"{"server":{"host":"127.0.0.1","port":0}}"#;
    const INVALID_FILE: &'static str =
        r#"{"server":{"host":"invalid-host","port":"invalid-port"}}"#;
    const LOCALHOST_PROFILE: &'static str = r#"{"server":{"host":"localhost","port":0}}"#;
    const INVALID_VALUE: &'static str = "invalid-lower-priority";
    const CANARY: &'static str = "secret-canary";
    const MISSHAPED_SECRET: &'static str = "token=secret-canary";
    const CONFIGURATION_CODE: &'static str = "YC2010";
    const UNREACHABLE_BACKEND: &'static str = "http://127.0.0.1:9";
    const KEY_MODE: u32 = 0o600;
    const BUNDLE_SECONDS: u64 = 600;
    const INVALID_HOSTS: [&'static str; 3] = ["example.com", "a..localhost", ".localhost"];

    fn bundled() -> Result<FrontendProject, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let mut bundle = RunningProcess::start(project.kwyckr("bundle", &[])?)?;
        let status = bundle
            .exit_within(Duration::from_secs(Self::BUNDLE_SECONDS))?
            .ok_or("kwyckr bundle did not exit")?;
        let lines = bundle.all_lines();
        assert!(status.success(), "{lines:?}");
        Ok(project)
    }

    fn command(project: &FrontendProject, extra: &[&str]) -> Result<Command, Box<dyn Error>> {
        let key = project.key_file(FrontendProject::VALID_KEY, Self::KEY_MODE)?;
        let key = key.to_string_lossy().into_owned();
        let mut arguments = vec![
            "--backend",
            Self::UNREACHABLE_BACKEND,
            "--key-file",
            key.as_str(),
        ];
        arguments.extend_from_slice(extra);
        let mut command = project.kwyckr("start", &arguments)?;
        for name in Self::PARENT_VARIABLES {
            command.env_remove(name);
        }
        Ok(command)
    }

    fn ready_line(command: Command) -> Result<String, Box<dyn Error>> {
        let mut process = RunningProcess::start(command)?;
        let line = process.ready(Self::READY_AT)?;
        let _stopped = process.stop()?;
        Ok(line)
    }

    fn shown(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn refused(command: &mut Command) -> Result<String, Box<dyn Error>> {
        let output = command.output()?;
        let shown = Self::shown(&output);
        assert!(!output.status.success(), "{shown}");
        Ok(shown)
    }
}

#[test]
fn the_file_host_and_port_choose_where_kwyckr_start_binds() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(ConfiguredStart::APPLICATION, ConfiguredStart::LOOPBACK_FILE)?;
    let line = ConfiguredStart::ready_line(ConfiguredStart::command(&project, &[])?)?;
    assert!(line.contains(ConfiguredStart::LOOPBACK_URL), "{line}");
    Ok(())
}

#[test]
fn the_profile_named_by_the_profile_option_wins_over_the_base_file() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(ConfiguredStart::APPLICATION, ConfiguredStart::INVALID_FILE)?;
    project.write(
        ConfiguredStart::TEST_PROFILE,
        ConfiguredStart::LOCALHOST_PROFILE,
    )?;
    let command = ConfiguredStart::command(
        &project,
        &[ConfiguredStart::PROFILE_OPTION, ConfiguredStart::PROFILE],
    )?;
    let line = ConfiguredStart::ready_line(command)?;
    assert!(line.contains(ConfiguredStart::LOOPBACK_URL), "{line}");
    Ok(())
}

#[test]
fn a_host_and_port_from_the_parent_environment_are_refused() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(ConfiguredStart::APPLICATION, ConfiguredStart::INVALID_FILE)?;
    let mut command = ConfiguredStart::command(&project, &[])?;
    command
        .env(ConfiguredStart::HOST_VARIABLE, ConfiguredStart::LOOPBACK)
        .env(ConfiguredStart::PORT_VARIABLE, ConfiguredStart::ANY_PORT);
    let shown = ConfiguredStart::refused(&mut command)?;
    assert!(
        shown.contains(ConfiguredStart::CONFIGURATION_CODE),
        "{shown}"
    );
    Ok(())
}

#[test]
fn explicit_flags_win_over_invalid_file_and_environment_values() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(ConfiguredStart::APPLICATION, ConfiguredStart::INVALID_FILE)?;
    let mut command = ConfiguredStart::command(
        &project,
        &[
            ConfiguredStart::HOST,
            ConfiguredStart::LOOPBACK,
            ConfiguredStart::PORT,
            ConfiguredStart::ANY_PORT,
        ],
    )?;
    command
        .env(
            ConfiguredStart::HOST_VARIABLE,
            ConfiguredStart::INVALID_VALUE,
        )
        .env(
            ConfiguredStart::PORT_VARIABLE,
            ConfiguredStart::INVALID_VALUE,
        );
    let line = ConfiguredStart::ready_line(command)?;
    assert!(line.contains(ConfiguredStart::LOOPBACK_URL), "{line}");
    Ok(())
}

#[test]
fn a_public_host_in_the_file_is_refused() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(
        ConfiguredStart::APPLICATION,
        r#"{"server":{"host":"0.0.0.0","port":0}}"#,
    )?;
    let shown = ConfiguredStart::refused(&mut ConfiguredStart::command(&project, &[])?)?;
    assert!(shown.contains("YC1301"), "{shown}");
    Ok(())
}

#[test]
fn invalid_configuration_is_refused_without_showing_its_values() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(
        ConfiguredStart::APPLICATION,
        r#"{"datasource":{"password":"secret-canary"},"unexpected":"secret-canary"}"#,
    )?;
    let shown = ConfiguredStart::refused(&mut ConfiguredStart::command(&project, &[])?)?;
    assert!(!shown.contains(ConfiguredStart::CANARY), "{shown}");
    Ok(())
}

#[test]
fn a_misshaped_secret_name_in_the_env_file_is_refused_without_showing_it() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(ConfiguredStart::APPLICATION, "{}")?;
    project.write(ConfiguredStart::ENV_FILE, ConfiguredStart::MISSHAPED_SECRET)?;
    let shown = ConfiguredStart::refused(&mut ConfiguredStart::command(&project, &[])?)?;
    assert!(
        shown.contains(ConfiguredStart::CONFIGURATION_CODE),
        "{shown}"
    );
    assert!(!shown.contains(ConfiguredStart::CANARY), "{shown}");
    Ok(())
}

#[test]
fn a_name_under_localhost_binds_loopback_and_prints_the_name() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    let command = ConfiguredStart::command(
        &project,
        &[
            ConfiguredStart::HOST,
            "shop.localhost",
            ConfiguredStart::PORT,
            ConfiguredStart::ANY_PORT,
        ],
    )?;
    let line = ConfiguredStart::ready_line(command)?;
    assert!(line.contains("ready at http://shop.localhost:"), "{line}");
    Ok(())
}

#[test]
fn a_profile_name_under_localhost_is_printed_in_lower_case() -> TestResult {
    let project = ConfiguredStart::bundled()?;
    project.write(
        ConfiguredStart::TEST_PROFILE,
        r#"{"server":{"host":"Admin.Localhost","port":0}}"#,
    )?;
    let command = ConfiguredStart::command(
        &project,
        &[ConfiguredStart::PROFILE_OPTION, ConfiguredStart::PROFILE],
    )?;
    let line = ConfiguredStart::ready_line(command)?;
    assert!(line.contains("ready at http://admin.localhost:"), "{line}");
    Ok(())
}

fn an_invalid_host_is_refused_with_the_localhost_advice(host: &str) {
    let refusal = ConfiguredStart::bundled().and_then(|project| {
        let mut command = ConfiguredStart::command(
            &project,
            &[
                ConfiguredStart::HOST,
                host,
                ConfiguredStart::PORT,
                ConfiguredStart::ANY_PORT,
            ],
        )?;
        ConfiguredStart::refused(&mut command)
    });
    let shown = format!("{refusal:?}");
    assert!(shown.contains("KW1302"), "{host}: {shown}");
    assert!(shown.contains("a name under .localhost"), "{host}: {shown}");
}

one_test_per_case!(
    an_invalid_host_is_refused_before_kwyckr_start_binds,
    an_invalid_host_is_refused_with_the_localhost_advice,
    all ConfiguredStart::INVALID_HOSTS,
    [
        a_public_domain => "example.com",
        an_empty_label => "a..localhost",
        a_bare_dot_localhost => ".localhost",
    ]
);
