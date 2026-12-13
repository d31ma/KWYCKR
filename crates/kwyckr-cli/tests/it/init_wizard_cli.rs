use crate::client_coverage_cli::CoverageProject;
use crate::one_test_per_case::one_test_per_case;
use std::error::Error;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

type CheckResult = Result<(), Box<dyn Error>>;

struct WizardCase {
    name: &'static str,
    flags: &'static [&'static str],
    typescript_client: bool,
    test_compiler: Option<&'static str>,
}

impl WizardCase {
    const DEFAULTS: &'static str = "defaults";
    const TYPESCRIPT_DART_RUST: &'static str = "client-typescript-dart-rust";
    const CSHARP_GO_RUBY: &'static str = "client-csharp-go-ruby";
    const NATIVE_SWIFT_KOTLIN: &'static str = "client-native-swift-kotlin";
    const JAVASCRIPT_HTTP_CLIENT: &'static str = "client-javascript-http-client";
    const TYPESCRIPT_HTTP_CLIENT: &'static str = "client-typescript-http-client";
    const SWIFT_COMPILER: &'static str = "swiftc";
    const MATRIX: [Self; 6] = [
        Self {
            name: Self::DEFAULTS,
            flags: &[],
            typescript_client: false,
            test_compiler: None,
        },
        Self {
            name: Self::TYPESCRIPT_DART_RUST,
            flags: &[
                "--realm",
                "client",
                "--tac",
                "ts,dart,rs",
                "--target",
                "web,macos",
            ],
            typescript_client: true,
            test_compiler: None,
        },
        Self {
            name: Self::CSHARP_GO_RUBY,
            flags: &["--realm", "client", "--tac", "cs,go,rb"],
            typescript_client: false,
            test_compiler: None,
        },
        Self {
            name: Self::NATIVE_SWIFT_KOTLIN,
            flags: &[
                "--realm",
                "client",
                "--tac",
                "swift,kt",
                "--target",
                "web,macos,ios,android",
            ],
            typescript_client: false,
            test_compiler: Some(Self::SWIFT_COMPILER),
        },
        Self {
            name: Self::JAVASCRIPT_HTTP_CLIENT,
            flags: &["--realm", "client", "--features", "http-client"],
            typescript_client: false,
            test_compiler: None,
        },
        Self {
            name: Self::TYPESCRIPT_HTTP_CLIENT,
            flags: &[
                "--realm",
                "client",
                "--tac",
                "ts",
                "--features",
                "http-client",
            ],
            typescript_client: true,
            test_compiler: None,
        },
    ];

    fn named(name: &str) -> Result<&'static Self, Box<dyn Error>> {
        Self::MATRIX
            .iter()
            .find(|case| case.name == name)
            .ok_or_else(|| format!("no wizard case is named {name}").into())
    }

    fn passes_its_tests_with_coverage_and_builds(name: &str) -> CheckResult {
        let case = Self::named(name)?;
        let workspace = tempfile::tempdir()?;
        let project = Wizard::initialized(workspace.path(), case.name, case.flags)?;
        if Wizard::cannot_run(case, &project)? {
            return Ok(());
        }
        let tested = Wizard::run(
            Wizard::kwyckr()
                .args(Wizard::TEST_WITH_COVERAGE)
                .arg(&project),
        )?;
        let report = Wizard::text(&tested);
        assert!(tested.status.success(), "{name}: {report}");
        assert!(report.contains(Wizard::NONE_FAILED), "{name}: {report}");
        let built = Wizard::run(Wizard::kwyckr().arg(Wizard::BUILD).arg(&project))?;
        assert!(built.status.success(), "{name}: {}", Wizard::text(&built));
        Ok(())
    }
}

struct Wizard;

impl Wizard {
    const INIT: &'static str = "init";
    const ADD: &'static str = "add";
    const BUILD: &'static str = "build";
    const DOCTOR: &'static str = "doctor";
    const TYPES: &'static str = "types";
    const SKIP_TOOLS: &'static str = "--skip-tools";
    const PROJECT: &'static str = "--project";
    const HELP: &'static str = "--help";
    const TEST_WITH_COVERAGE: [&'static str; 2] = ["test", "--coverage"];
    const NONE_FAILED: &'static str = " 0 failed.";
    const NODE_MODULES: &'static str = "node_modules";
    const COMPILER: &'static str = ".bin/tsc";
    const WINDOWS_COMPILER: &'static str = ".bin/tsc.cmd";
    const ALREADY_EXISTS: &'static str = "KW1402";
    const NEEDS_A_SERVER: &'static str = "KW1408";
    const HTTP_CLIENT: &'static str = "http-client";
    const CLIENT: &'static str = "client";
    const CLIENT_LANGUAGES: &'static str =
        "js, ts, dart, rs, cs, fs, go, rb, lua, cpp, swift, kt, java, py";
    const SERVER_LANGUAGES: &'static str =
        "js, ts, py, go, java, groovy, kt, cs, fs, php, rb, lua, rs, dart, cpp";
    const LANGUAGE_REALM_JOINER: &'static str = "for";

    fn kwyckr() -> Command {
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
    }

    fn run(command: &mut Command) -> Result<Output, Box<dyn Error>> {
        Ok(command.output()?)
    }

    fn text(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn initialized(
        workspace: &Path,
        name: &str,
        flags: &[&str],
    ) -> Result<PathBuf, Box<dyn Error>> {
        let project = workspace.join(name);
        let output = Self::run(
            Self::kwyckr()
                .arg(Self::INIT)
                .arg(&project)
                .args(flags)
                .arg(Self::SKIP_TOOLS),
        )?;
        assert!(output.status.success(), "{name}: {}", Self::text(&output));
        Ok(project)
    }

    fn add(project: &Path, what: &[&str]) -> Result<Output, Box<dyn Error>> {
        Self::run(
            Self::kwyckr()
                .arg(Self::ADD)
                .args(what)
                .args([Self::SKIP_TOOLS, Self::PROJECT])
                .arg(project),
        )
    }

    fn doctor_ready(project: &Path) -> Result<bool, Box<dyn Error>> {
        let output = Self::run(Self::kwyckr().arg(Self::DOCTOR).arg(project))?;
        let ready = output.status.success();
        if !ready {
            eprintln!(
                "skipping {}: a client toolchain is missing\n{}",
                project.display(),
                Self::text(&output)
            );
        }
        Ok(ready)
    }

    fn cannot_run(case: &WizardCase, project: &Path) -> Result<bool, Box<dyn Error>> {
        if Self::compiler_missing(case.test_compiler) {
            eprintln!(
                "skipping {}: the compiler for its test units is unavailable",
                case.name
            );
            return Ok(true);
        }
        let linked = Self::link_typescript_when_needed(case.typescript_client, project)?;
        if !linked {
            eprintln!(
                "skipping {}: the repository has no TypeScript compiler in node_modules",
                case.name
            );
            return Ok(true);
        }
        Ok(!Self::doctor_ready(project)?)
    }

    fn compiler_missing(compiler: Option<&str>) -> bool {
        let Some(program) = compiler else {
            return false;
        };
        !CoverageProject::available(program)
    }

    fn link_typescript_when_needed(needed: bool, project: &Path) -> Result<bool, Box<dyn Error>> {
        if !needed {
            return Ok(true);
        }
        Self::link_typescript(project)
    }

    fn repository_modules() -> Option<PathBuf> {
        let modules = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(Self::NODE_MODULES);
        modules.join(Self::COMPILER).is_file().then_some(modules)
    }

    fn repository_compiler(modules: &Path) -> PathBuf {
        if cfg!(windows) {
            return modules.join(Self::WINDOWS_COMPILER);
        }
        modules.join(Self::COMPILER)
    }

    fn link_typescript(project: &Path) -> Result<bool, Box<dyn Error>> {
        let Some(modules) = Self::repository_modules() else {
            return Ok(false);
        };
        #[cfg(unix)]
        std::os::unix::fs::symlink(&modules, project.join(Self::NODE_MODULES))?;
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&modules, project.join(Self::NODE_MODULES))?;
        Ok(true)
    }

    fn help(arguments: &[&str]) -> Result<String, Box<dyn Error>> {
        let output = Self::run(Self::kwyckr().args(arguments).arg(Self::HELP))?;
        Ok(String::from_utf8_lossy(&output.stdout).replace(['\n', ' '], ""))
    }

    fn joined(languages: &str) -> String {
        languages.replace(' ', "")
    }
}

fn generated_combination_passes_its_tests_with_coverage_and_builds(name: &str) {
    let outcome = WizardCase::passes_its_tests_with_coverage_and_builds(name);
    assert!(outcome.is_ok(), "{name}: {outcome:?}");
}

one_test_per_case!(
    every_generated_client_combination_passes_its_tests_with_coverage_and_builds,
    generated_combination_passes_its_tests_with_coverage_and_builds,
    all WizardCase::MATRIX.map(|case| case.name),
    [
        defaults => WizardCase::DEFAULTS,
        client_typescript_dart_rust => WizardCase::TYPESCRIPT_DART_RUST,
        client_csharp_go_ruby => WizardCase::CSHARP_GO_RUBY,
        client_native_swift_kotlin => WizardCase::NATIVE_SWIFT_KOTLIN,
        client_javascript_http_client => WizardCase::JAVASCRIPT_HTTP_CLIENT,
        client_typescript_http_client => WizardCase::TYPESCRIPT_HTTP_CLIENT,
    ]
);

#[test]
fn the_questions_can_be_answered_from_a_script() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("asked");
    let mut child = Wizard::kwyckr()
        .arg(Wizard::INIT)
        .arg(&project)
        .args(["--interactive", Wizard::SKIP_TOOLS])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("the child has no input")?
        .write_all(b"2\nts\n\n\n")?;
    let output = child.wait_with_output()?;
    let shown = Wizard::text(&output);
    assert!(output.status.success(), "{shown}");
    assert!(shown.contains("1. What should the app have?"), "{shown}");
    assert!(
        shown.contains("Which languages do you want for the pages (Tac)?"),
        "{shown}"
    );
    assert!(shown.contains("Where should the app run?"), "{shown}");
    assert!(!shown.contains("server (Yon)? You can"), "{shown}");
    assert!(
        project
            .join("client/services/TypeScriptGreetingService.ts")
            .is_file()
    );
    assert!(!project.join("server").exists());
    Ok(())
}

#[test]
fn without_a_terminal_and_without_options_init_uses_the_defaults_and_only_prints_install_commands()
-> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("quiet");
    let output = Wizard::run(
        Wizard::kwyckr()
            .arg(Wizard::INIT)
            .arg(&project)
            .env("PATH", "")
            .stdin(Stdio::null()),
    )?;
    let shown = Wizard::text(&output);
    assert!(output.status.success(), "{shown}");
    assert!(
        shown.contains("Checking the tools that this app needs"),
        "{shown}"
    );
    assert!(
        shown.contains("Bun, the JavaScript and TypeScript runtime is missing"),
        "{shown}"
    );
    assert!(
        shown.contains("Run the command again with --yes"),
        "{shown}"
    );
    assert!(!project.join(Wizard::NODE_MODULES).exists());
    assert!(project.join("client/services/ShellService.js").is_file());
    Ok(())
}

#[test]
fn invalid_choices_fail_before_any_file_is_written() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("refused");
    let output = Wizard::run(Wizard::kwyckr().arg(Wizard::INIT).arg(&project).args([
        "--realm",
        Wizard::CLIENT,
        "--features",
        "sockets",
    ]))?;
    assert!(!output.status.success());
    assert!(
        Wizard::text(&output).contains(Wizard::NEEDS_A_SERVER),
        "{}",
        Wizard::text(&output)
    );
    assert!(!project.exists());
    Ok(())
}

#[test]
fn add_extends_an_existing_app_with_client_parts() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = Wizard::initialized(workspace.path(), "grown", &["--realm", Wizard::CLIENT])?;
    let language = Wizard::add(&project, &["language", Wizard::CLIENT, "rb"])?;
    assert!(language.status.success(), "{}", Wizard::text(&language));
    assert!(
        Wizard::text(&language).contains("created client/services/RubyGreetingService.rb"),
        "{}",
        Wizard::text(&language)
    );
    let feature = Wizard::add(&project, &["feature", Wizard::HTTP_CLIENT])?;
    assert!(feature.status.success(), "{}", Wizard::text(&feature));
    assert!(project.join("client/remotes/HelloClient.js").is_file());
    let target = Wizard::add(&project, &["target", "linux"])?;
    assert!(target.status.success(), "{}", Wizard::text(&target));
    let again = Wizard::add(&project, &["feature", Wizard::HTTP_CLIENT])?;
    assert!(!again.status.success());
    assert!(
        Wizard::text(&again).contains(Wizard::ALREADY_EXISTS),
        "{}",
        Wizard::text(&again)
    );
    Ok(())
}

#[test]
fn an_extended_client_app_passes_its_tests_with_coverage() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = Wizard::initialized(workspace.path(), "tested", &["--realm", Wizard::CLIENT])?;
    let language = Wizard::add(&project, &["language", Wizard::CLIENT, "rb"])?;
    assert!(language.status.success(), "{}", Wizard::text(&language));
    let feature = Wizard::add(&project, &["feature", Wizard::HTTP_CLIENT])?;
    assert!(feature.status.success(), "{}", Wizard::text(&feature));
    if !Wizard::doctor_ready(&project)? {
        return Ok(());
    }
    let tested = Wizard::run(
        Wizard::kwyckr()
            .args(Wizard::TEST_WITH_COVERAGE)
            .arg(&project),
    )?;
    let report = Wizard::text(&tested);
    assert!(tested.status.success(), "{report}");
    assert!(report.contains(Wizard::NONE_FAILED), "{report}");
    Ok(())
}

#[test]
fn a_java_page_service_passes_its_tests_with_coverage_and_builds_with_teavm() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = Wizard::initialized(
        workspace.path(),
        "client-java",
        &["--realm", Wizard::CLIENT, "--tac", "java"],
    )?;
    assert!(
        project
            .join("client/services/JavaGreetingService.java")
            .is_file()
    );
    assert!(
        project
            .join("client/tests/JavaGreetingServiceTest.java")
            .is_file()
    );
    assert!(
        project
            .join("client/components/greeting/java/tac.html")
            .is_file()
    );
    if !Wizard::doctor_ready(&project)? {
        return Ok(());
    }
    let tested = Wizard::run(
        Wizard::kwyckr()
            .args(Wizard::TEST_WITH_COVERAGE)
            .arg(&project),
    )?;
    let report = Wizard::text(&tested);
    assert!(tested.status.success(), "{report}");
    assert!(report.contains(Wizard::NONE_FAILED), "{report}");
    assert!(report.contains("called   greet"), "{report}");
    let built = Wizard::run(Wizard::kwyckr().arg(Wizard::BUILD).arg(&project))?;
    assert!(built.status.success(), "{}", Wizard::text(&built));
    assert!(
        project
            .join("dist/.tachyon/services/java/services.wasm")
            .is_file()
    );
    Ok(())
}

#[test]
fn help_lists_every_language_that_init_and_add_accept() -> CheckResult {
    let init = Wizard::help(&[Wizard::INIT])?;
    let add = Wizard::help(&[Wizard::ADD, "language"])?;
    let client = Wizard::joined(Wizard::CLIENT_LANGUAGES);
    let server = Wizard::joined(Wizard::SERVER_LANGUAGES);
    let client_in_add = format!(
        "{client}{}{}",
        Wizard::LANGUAGE_REALM_JOINER,
        Wizard::CLIENT
    );
    let server_in_add = format!("{server}{}server", Wizard::LANGUAGE_REALM_JOINER);
    assert!(init.contains(&client), "{client}: {init}");
    assert!(init.contains(&server), "{server}: {init}");
    assert!(add.contains(&client_in_add), "{client}: {add}");
    assert!(add.contains(&server_in_add), "{server}: {add}");
    Ok(())
}

#[test]
fn init_accepts_every_client_language_that_help_lists() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let client = Wizard::joined(Wizard::CLIENT_LANGUAGES);
    let project = Wizard::initialized(
        workspace.path(),
        "every-language",
        &["--realm", Wizard::CLIENT, "--tac", &client],
    )?;
    assert!(project.join("client/services").is_dir());
    Ok(())
}

struct FeatureProject;

impl FeatureProject {
    const JAVASCRIPT: &'static str = "javascript";
    const TYPESCRIPT: &'static str = "typescript";
    const NAMES: [&'static str; 2] = [Self::JAVASCRIPT, Self::TYPESCRIPT];
    const EVERY_FEATURE: &'static str = "storage,sockets,topics,streams,http-client,error-handlers";
    const CLIENT_CONFIG: &'static str = "client/jsconfig.json";
    const TEST: &'static str = "test";
    const PROJECT_FLAG: &'static str = "-p";

    fn languages(name: &str) -> &'static [&'static str] {
        if name == Self::TYPESCRIPT {
            return &["--tac", "ts", "--yon", "ts"];
        }
        &[]
    }

    fn type_checks_and_passes_its_client_tests(name: &str) -> CheckResult {
        let Some(modules) = Wizard::repository_modules() else {
            eprintln!("skipping: the repository has no TypeScript compiler in node_modules");
            return Ok(());
        };
        let workspace = tempfile::tempdir()?;
        let mut flags = Self::languages(name).to_vec();
        flags.extend(["--features", Self::EVERY_FEATURE]);
        let project = Wizard::initialized(workspace.path(), name, &flags)?;
        assert!(Wizard::link_typescript(&project)?);
        let types = Wizard::run(Wizard::kwyckr().arg(Wizard::TYPES).arg(&project))?;
        assert!(types.status.success(), "{name}: {}", Wizard::text(&types));
        let checked = Wizard::run(
            Command::new(Wizard::repository_compiler(&modules))
                .arg(Self::PROJECT_FLAG)
                .arg(project.join(Self::CLIENT_CONFIG)),
        )?;
        assert!(
            checked.status.success(),
            "{name}: {}",
            Wizard::text(&checked)
        );
        let tested = Wizard::run(Wizard::kwyckr().arg(Self::TEST).arg(&project))?;
        let report = Wizard::text(&tested);
        assert!(tested.status.success(), "{name}: {report}");
        assert!(report.contains(Wizard::NONE_FAILED), "{name}: {report}");
        Ok(())
    }
}

fn feature_client_type_checks_and_passes_its_tests(name: &str) {
    let outcome = FeatureProject::type_checks_and_passes_its_client_tests(name);
    assert!(outcome.is_ok(), "{name}: {outcome:?}");
}

one_test_per_case!(
    every_feature_client_type_checks_and_passes_its_tests,
    feature_client_type_checks_and_passes_its_tests,
    all FeatureProject::NAMES,
    [
        javascript => FeatureProject::JAVASCRIPT,
        typescript => FeatureProject::TYPESCRIPT,
    ]
);
