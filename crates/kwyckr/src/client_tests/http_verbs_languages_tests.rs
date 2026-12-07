#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use crate::program_probe::ProgramProbe;
use crate::required_toolchain::RequiredToolchain;
use std::path::Path;

struct HttpVerbProject;

impl HttpVerbProject {
    const LANGUAGES: [(&'static str, &'static str); 12] = [
        ("js", "node"),
        ("ts", "node"),
        ("dart", "dart"),
        ("rs", "cargo"),
        ("cs", "dotnet"),
        ("kt", "kotlinc"),
        ("swift", "swiftc"),
        ("go", "go"),
        ("rb", "ruby"),
        ("py", "python3"),
        ("lua", "lua"),
        ("hpp", "clang++"),
    ];
    const VERBS: [&'static str; 3] = ["put", "patch", "delete"];
    const POSTED: [&'static str; 3] = ["ts", "rs", "swift"];
    const ERROR_BODIES: [&'static str; 12] = [
        "go", "js", "ts", "rs", "hpp", "cs", "dart", "rb", "py", "lua", "kt", "swift",
    ];
    const POST: &'static str = "post";
    const ERROR_BODY: &'static str = "errorbody";
    const VERSION_FLAGS: [(&'static str, &'static str); 3] =
        [("kotlinc", "-version"), ("go", "version"), ("lua", "-v")];
    const DEFAULT_VERSION_FLAG: &'static str = "--version";
    const INSTALLED_IN_CI: [&'static str; 9] = [
        "node", "dart", "cargo", "dotnet", "kotlinc", "go", "ruby", "lua", "clang++",
    ];
    const VERBS_FIXTURE: &'static str = "tests/fixtures/tac-http-verbs";
    const STATUS_FIXTURE: &'static str = "tests/fixtures/tac-http-status/js";
    const STATUS_UNIT: &'static str = "client/tests/ClaimServiceTest.js";
    const STATUS_CASES: usize = 7;
    const NODE: &'static str = "node";

    fn version_flag(program: &str) -> &'static str {
        Self::VERSION_FLAGS
            .into_iter()
            .find(|(name, _)| *name == program)
            .map_or(Self::DEFAULT_VERSION_FLAG, |(_, flag)| flag)
    }

    fn tool_available(program: &str) -> bool {
        let found = ProgramProbe::answers(program, Self::version_flag(program));
        Self::required_when_installed_in_ci(program, found)
    }

    fn required_when_installed_in_ci(program: &str, found: bool) -> bool {
        if !Self::INSTALLED_IN_CI.contains(&program) {
            return found;
        }
        RequiredToolchain::checked(program, found)
    }

    fn any_tool_available() -> bool {
        Self::LANGUAGES
            .into_iter()
            .any(|(_, program)| Self::tool_available(program))
    }

    fn program_for(wanted: &str) -> &'static str {
        Self::LANGUAGES
            .into_iter()
            .find(|(extension, _)| *extension == wanted)
            .map_or_else(
                || panic!("no HTTP verb language uses .{wanted}"),
                |(_, program)| program,
            )
    }

    fn copy(from: &Path, to: &Path) {
        for entry in std::fs::read_dir(from).expect("fixture folder").flatten() {
            Self::copy_entry(&entry.path(), &to.join(entry.file_name()));
        }
    }

    fn copy_entry(from: &Path, to: &Path) {
        if from.is_dir() {
            std::fs::create_dir_all(to).expect("folder");
            Self::copy(from, to);
            return;
        }
        std::fs::copy(from, to).expect("fixture file");
    }

    fn fixture(relative: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn expected_verbs(extension: &str) -> Vec<&'static str> {
        Self::VERBS
            .into_iter()
            .chain(Self::POSTED.contains(&extension).then_some(Self::POST))
            .chain(
                Self::ERROR_BODIES
                    .contains(&extension)
                    .then_some(Self::ERROR_BODY),
            )
            .collect()
    }

    fn case_verbs(report: &super::TestReport) -> Vec<String> {
        report
            .cases
            .iter()
            .map(|case| case.name.to_lowercase().replace('_', ""))
            .collect()
    }

    fn assert_has_case(extension: &str, verbs: &[String], verb: &str, report: &super::TestReport) {
        assert!(
            verbs
                .iter()
                .any(|name| name.starts_with(&format!("test{verb}"))),
            "{extension} has no {verb} case: {report:?}"
        );
    }

    fn assert_unit_passes(extension: &str) {
        let root = tempfile::tempdir().expect("project");
        Self::copy(
            &Self::fixture(Self::VERBS_FIXTURE).join(extension),
            root.path(),
        );
        let unit = format!("client/tests/OrderServiceTest.{extension}");
        let report = super::run(root.path(), Path::new(&unit))
            .unwrap_or_else(|failure| panic!("{extension}: {failure}"));
        let expected = Self::expected_verbs(extension);
        let verbs = Self::case_verbs(&report);
        assert_eq!(verbs.len(), expected.len(), "{extension}: {report:?}");
        for verb in expected {
            Self::assert_has_case(extension, &verbs, verb, &report);
        }
        assert!(
            report.cases.iter().all(|case| case.passed),
            "{extension}: {report:?}"
        );
    }

    fn check(extension: &str) {
        let program = Self::program_for(extension);
        if !Self::tool_available(program) {
            eprintln!("skipping the {extension} HTTP verb unit: {program} is unavailable");
            return;
        }
        Self::assert_unit_passes(extension);
    }

    fn status_report() -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        Self::copy(&Self::fixture(Self::STATUS_FIXTURE), root.path());
        super::run(root.path(), Path::new(Self::STATUS_UNIT))
            .unwrap_or_else(|failure| panic!("js: {failure}"))
    }
}

fn sends_write_verbs_and_headers_in(extension: &str) {
    HttpVerbProject::check(extension);
}

one_test_per_case!(
    a_tac_http_client_sends_its_write_verbs_and_headers_in_every_language,
    sends_write_verbs_and_headers_in,
    all HttpVerbProject::LANGUAGES.map(|(extension, _)| extension),
    [
        javascript => "js",
        typescript => "ts",
        dart => "dart",
        rust => "rs",
        csharp => "cs",
        kotlin => "kt",
        swift => "swift",
        go => "go",
        ruby => "rb",
        python => "py",
        lua => "lua",
        cpp => "hpp",
    ]
);

#[test]
fn at_least_one_tac_http_verb_language_toolchain_is_installed() {
    assert!(
        HttpVerbProject::any_tool_available(),
        "no Tac language toolchain is installed"
    );
}

#[test]
fn a_javascript_http_adapter_passes_only_a_checked_error_status() {
    if !HttpVerbProject::tool_available(HttpVerbProject::NODE) {
        eprintln!("skipping the JavaScript HTTP status unit: node is unavailable");
        return;
    }
    let report = HttpVerbProject::status_report();
    assert_eq!(
        report.cases.len(),
        HttpVerbProject::STATUS_CASES,
        "{report:?}"
    );
    assert!(report.cases.iter().all(|case| case.passed), "{report:?}");
}
