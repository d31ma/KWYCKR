use crate::one_test_per_case::one_test_per_case;
use std::error::Error;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) type CheckResult = Result<(), Box<dyn Error>>;

pub(crate) struct TestRun {
    pub(crate) passed: bool,
    pub(crate) report: String,
}

pub(crate) struct CoverageProject;

impl CoverageProject {
    pub(crate) const TEST: &'static str = "test";
    pub(crate) const COVERAGE: &'static str = "--coverage";
    pub(crate) const ALLOW_UNTESTED: &'static str = "TAC_ALLOW_UNTESTED";
    pub(crate) const RECORD: &'static str = ".tachyon/coverage/calls.json";
    pub(crate) const COVERED_METHOD: &'static str = "CounterService.total";
    pub(crate) const FIRST_CASE: &'static str = "CounterServiceTest.testCounts";
    pub(crate) const FAILED_TESTS: &'static str = "YC2020";
    pub(crate) const UNCALLED_METHODS: &'static str = "YC2022";
    const CONTINUOUS_INTEGRATION: &'static str = "CI";
    const INSTALLED_IN_CI: [&'static str; 10] = [
        "node", "ruby", "dart", "cargo", "dotnet", "go", "kotlinc", "python3", "javac", "clang++",
    ];
    const INSTALLED_IN_MACOS_CI: &'static str = "swiftc";
    const WINDOWS_SHELL: &'static str = "cmd";
    const WINDOWS_SHELL_RUN: [&'static str; 2] = ["/D", "/C"];
    const VERSION_FLAG: &'static str = "--version";
    const GO_VERSION_FLAG: &'static str = "version";
    const KOTLIN_VERSION_FLAG: &'static str = "-version";
    const GO: &'static str = "go";
    const KOTLIN: &'static str = "kotlinc";
    const PYTHON: &'static str = "python3";
    const WINDOWS_PYTHON: &'static str = "python";

    pub(crate) fn kwyckr() -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kwyckr"));
        command.env_remove(Self::ALLOW_UNTESTED);
        command
    }

    pub(crate) fn test(root: &Path) -> Result<TestRun, Box<dyn Error>> {
        let output = Self::kwyckr()
            .args([Self::TEST, Self::COVERAGE])
            .arg(root)
            .output()?;
        Ok(TestRun {
            passed: output.status.success(),
            report: format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
        })
    }

    pub(crate) fn write(root: &Path, relative: &str, source: &str) -> CheckResult {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the file has no folder")?)?;
        std::fs::write(path, source)?;
        Ok(())
    }

    pub(crate) fn first_case(root: &Path, method: &str) -> Result<Option<String>, Box<dyn Error>> {
        let text = std::fs::read_to_string(root.join(Self::RECORD))?;
        let record: serde_json::Value = serde_json::from_str(&text)?;
        Ok(record["realms"]["client"][method]
            .as_str()
            .map(str::to_owned))
    }

    pub(crate) fn record_successful(root: &Path) -> Result<Option<bool>, Box<dyn Error>> {
        let text = std::fs::read_to_string(root.join(Self::RECORD))?;
        let record: serde_json::Value = serde_json::from_str(&text)?;
        Ok(record["successful"].as_bool())
    }

    pub(crate) fn available(program: &str) -> bool {
        let found = Self::installed(program);
        assert!(
            found || !Self::required(program),
            "{program} is installed in CI, so this test must run there instead of skipping"
        );
        found
    }

    fn required(program: &str) -> bool {
        let in_ci = std::env::var_os(Self::CONTINUOUS_INTEGRATION).is_some();
        let installed_everywhere = Self::INSTALLED_IN_CI.contains(&program);
        let installed_on_macos =
            cfg!(target_os = "macos") && program == Self::INSTALLED_IN_MACOS_CI;
        in_ci && (installed_everywhere || installed_on_macos)
    }

    fn installed(program: &str) -> bool {
        let name = Self::command_name(program);
        let flag = Self::version_flag(program);
        let mut shell = Command::new(Self::WINDOWS_SHELL);
        shell.args(Self::WINDOWS_SHELL_RUN).arg(name);
        [Some(Command::new(name)), cfg!(windows).then_some(shell)]
            .into_iter()
            .flatten()
            .any(|mut command| Self::succeeds(command.arg(flag)))
    }

    fn succeeds(command: &mut Command) -> bool {
        command
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    fn version_flag(program: &str) -> &'static str {
        match program {
            Self::GO => Self::GO_VERSION_FLAG,
            Self::KOTLIN => Self::KOTLIN_VERSION_FLAG,
            _ => Self::VERSION_FLAG,
        }
    }

    fn command_name(program: &str) -> &str {
        if cfg!(windows) && program == Self::PYTHON {
            return Self::WINDOWS_PYTHON;
        }
        program
    }
}

pub(crate) struct NamedMethod {
    pub(crate) extension: &'static str,
    pub(crate) program: &'static str,
    method: &'static str,
    case: &'static str,
    service: &'static str,
    setup: &'static str,
    unit: &'static str,
    pub(crate) named: &'static str,
    pub(crate) called: &'static str,
}

impl NamedMethod {
    const CHECK: &'static str = "CHECK";
    pub(crate) const JAVASCRIPT_FAILING_CHECK: &'static str = "new CounterService().total() !== 2";
    pub(crate) const CASES: [NamedMethod; 12] = [
        NamedMethod {
            extension: "js",
            program: "node",
            method: "total",
            case: "testCounts",
            service: "@Service\nexport default class CounterService {\n  total() {\n    return 2\n  }\n}\n",
            setup: "@TestSetup\nclass CounterTestSetup {\n  static configure() {\n    return {}\n  }\n}\n",
            unit: "@Test(CounterTestSetup, {\"partition\":\"tests\"})\nexport default class CounterServiceTest {\n  async testCounts() {\n    Assert.isTrue(CHECK, 'counted')\n  }\n}\n",
            named: "'CounterService.total' !== ''",
            called: "new CounterService().total() === 2",
        },
        NamedMethod {
            extension: "ts",
            program: "node",
            method: "total",
            case: "testCounts",
            service: "@Service\nexport default class CounterService {\n  total(): number {\n    return 2\n  }\n}\n",
            setup: "@TestSetup\nclass CounterTestSetup {\n  static configure() {\n    return {}\n  }\n}\n",
            unit: "@Test(CounterTestSetup, {\"partition\":\"tests\"})\nexport default class CounterServiceTest {\n  async testCounts() {\n    Assert.isTrue(CHECK, 'counted')\n  }\n}\n",
            named: "'CounterService.total' !== ''",
            called: "new CounterService().total() === 2",
        },
        NamedMethod {
            extension: "rb",
            program: "ruby",
            method: "total",
            case: "test_counts",
            service: "#[Service]\nclass CounterService\n  def total\n    2\n  end\nend\n",
            setup: "#[TestSetup]\nclass CounterTestSetup\n  def self.configure(execution)\n    {}\n  end\nend\n",
            unit: "#[Test(CounterTestSetup, {\"partition\":\"tests\"})]\nclass CounterServiceTest\n  def test_counts\n    Assert.is_true(CHECK, 'counted')\n  end\nend\n",
            named: "'CounterService.total' != ''",
            called: "CounterService.new.total == 2",
        },
        NamedMethod {
            extension: "dart",
            program: "dart",
            method: "total",
            case: "testCounts",
            service: "@Service\nclass CounterService {\n  int total() => 2;\n}\n",
            setup: "@TestSetup\nclass CounterTestSetup {\n  static BehaviorAdapters configure(BehaviorExecution execution) {\n    return BehaviorAdapters();\n  }\n}\n",
            unit: "@Test(CounterTestSetup, {\"partition\":\"tests\"})\nclass CounterServiceTest {\n  Future<void> testCounts() async {\n    Assert.isTrue(CHECK, 'counted');\n  }\n}\n",
            named: "'CounterService.total'.isNotEmpty",
            called: "CounterService().total() == 2",
        },
        NamedMethod {
            extension: "rs",
            program: "cargo",
            method: "total",
            case: "testCounts",
            service: "#[Service]\n#[derive(Default)]\nstruct CounterService {}\n\nimpl CounterService {\n    fn total(&self) -> i32 {\n        2\n    }\n}\n",
            setup: "#[TestSetup]\nstruct CounterTestSetup {}\nimpl CounterTestSetup {\n    fn configure(_execution: &BehaviorExecution) -> BehaviorResult<BehaviorConfiguration> {\n        Ok(BehaviorConfiguration::default())\n    }\n}\n",
            unit: "#[Test(CounterTestSetup, {\"partition\":\"tests\"})]\nstruct CounterServiceTest {\n    behaviors: std::cell::RefCell<Option<BehaviorContext>>,\n}\nimpl CounterServiceTest {\n    fn new() -> Self {\n        Self { behaviors: std::cell::RefCell::new(None) }\n    }\n\n    fn testCounts(&self) {\n        Assert::is_true_with_message(CHECK, \"counted\");\n    }\n}\n",
            named: "!\"CounterService.total\".is_empty()",
            called: "CounterService::default().total() == 2",
        },
        NamedMethod {
            extension: "cs",
            program: "dotnet",
            method: "Total",
            case: "testCounts",
            service: "[Service]\npublic sealed class CounterService {\n    public int Total() { return 2; }\n}\n",
            setup: "[TestSetup]\npublic sealed class CounterTestSetup {\n    public static BehaviorAdapters configure(BehaviorExecution execution) { return new BehaviorAdapters(); }\n}\n",
            unit: "[Test(typeof(CounterTestSetup), {\"partition\":\"tests\"})]\nsealed class CounterServiceTest {\n    void testCounts() {\n        Assert.isTrue(CHECK, \"counted\");\n    }\n}\n",
            named: "\"CounterService.Total\" != \"\"",
            called: "new CounterService().Total() == 2",
        },
        NamedMethod {
            extension: "go",
            program: "go",
            method: "Total",
            case: "TestCounts",
            service: "// @Service\ntype CounterService struct{}\n\nfunc (service *CounterService) Total() int {\n\treturn 2\n}\n",
            setup: "// @TestSetup\ntype CounterTestSetup struct{}\n\nfunc (CounterTestSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {\n\treturn &BehaviorConfiguration{}, nil\n}\n",
            unit: "// @Test(CounterTestSetup, {\"partition\":\"tests\"})\ntype CounterServiceTest struct {\n\tbehaviors *BehaviorContext\n}\n\nfunc (test *CounterServiceTest) TestCounts() {\n\tAssert.IsTrue(CHECK, \"counted\")\n}\n",
            named: "len(\"CounterService.Total\") > 0",
            called: "(&CounterService{}).Total() == 2",
        },
        NamedMethod {
            extension: "swift",
            program: "swiftc",
            method: "total",
            case: "testCounts",
            service: "@Service\nfinal class CounterService {\n    func total() -> Int { 2 }\n}\n",
            setup: "@TestSetup\nfinal class CounterTestSetup {\n    static func configure(_ execution: BehaviorExecution) -> BehaviorAdapters {\n        BehaviorAdapters()\n    }\n}\n",
            unit: "@Test(CounterTestSetup, {\"partition\":\"tests\"})\nfinal class CounterServiceTest {\n    func testCounts() async throws {\n        try Assert.isTrue(CHECK, \"counted\")\n    }\n}\n",
            named: "!\"CounterService.total\".isEmpty",
            called: "CounterService().total() == 2",
        },
        NamedMethod {
            extension: "kt",
            program: "kotlinc",
            method: "total",
            case: "testCounts",
            service: "@Service\nclass CounterService {\n    fun total(): Int = 2\n}\n",
            setup: "@TestSetup\nclass CounterTestSetup {\n    companion object {\n        fun configure(execution: Behaviors.Execution): Behaviors.Configuration = Behaviors.Configuration()\n    }\n}\n",
            unit: "@Test(CounterTestSetup::class, {\"partition\":\"tests\"})\nclass CounterServiceTest {\n    fun testCounts() {\n        Assert.isTrue(CHECK, \"counted\")\n    }\n}\n",
            named: "\"CounterService.total\".isNotEmpty()",
            called: "CounterService().total() == 2",
        },
        NamedMethod {
            extension: "py",
            program: "python3",
            method: "total",
            case: "test_counts",
            service: "@service\nclass CounterService:\n    def total(self) -> int:\n        return 2\n",
            setup: "@TestSetup\nclass CounterTestSetup:\n    @staticmethod\n    def configure(execution: object) -> dict[str, object]:\n        return {}\n",
            unit: "@Test(CounterTestSetup, {\"partition\":\"tests\"})\nclass CounterServiceTest:\n    def test_counts(self):\n        Assert.is_true(CHECK, 'counted')\n",
            named: "'CounterService.total' != ''",
            called: "CounterService().total() == 2",
        },
        NamedMethod {
            extension: "java",
            program: "javac",
            method: "total",
            case: "testCounts",
            service: "@Service\nclass CounterService {\n    int total() {\n        return 2;\n    }\n}\n",
            setup: "@TestSetup\nclass CounterTestSetup {\n    static Behaviors.Configuration configure(Behaviors.Execution execution) {\n        return new Behaviors.Configuration(java.util.Map.of(), java.util.Map.of(), java.util.Map.of(), null);\n    }\n}\n",
            unit: "@Test(CounterTestSetup.class, {\"partition\":\"tests\"})\nclass CounterServiceTest {\n    void testCounts() {\n        Assert.isTrue(CHECK, \"counted\");\n    }\n}\n",
            named: "!\"CounterService.total\".isEmpty()",
            called: "new CounterService().total() == 2",
        },
        NamedMethod {
            extension: "hpp",
            program: "clang++",
            method: "total",
            case: "testCounts",
            service: "#pragma once\n\nclass [[Service]] CounterService {\npublic:\n    int total() { return 2; }\n};\n",
            setup: "#pragma once\n\nclass [[TestSetup]] CounterTestSetup {\npublic:\n    static BehaviorAdapters configure() {\n        return BehaviorAdapters();\n    }\n};\n",
            unit: "#pragma once\n#include \"../services/CounterService.hpp\"\n\nclass [[Test(CounterTestSetup, {\"partition\":\"tests\"})]] CounterServiceTest {\npublic:\n    void testCounts() {\n        Assert::isTrue(CHECK, \"counted\");\n    }\n};\n",
            named: "!std::string(\"CounterService.total\").empty()",
            called: "construct<CounterService>().total() == 2",
        },
    ];

    pub(crate) fn javascript() -> &'static Self {
        &Self::CASES[0]
    }

    pub(crate) fn project(&self, root: &Path, check: &str) -> CheckResult {
        let extension = self.extension;
        CoverageProject::write(
            root,
            &format!("client/services/CounterService.{extension}"),
            self.service,
        )?;
        CoverageProject::write(
            root,
            &format!("client/tests/CounterTestSetup.{extension}"),
            self.setup,
        )?;
        CoverageProject::write(
            root,
            &format!("client/tests/CounterServiceTest.{extension}"),
            &self.unit.replace(Self::CHECK, check),
        )
    }

    fn named_extension(extension: &str) -> Result<&'static Self, Box<dyn Error>> {
        Self::CASES
            .iter()
            .find(|case| case.extension == extension)
            .ok_or_else(|| format!("no named-method case for {extension}").into())
    }

    fn named_fails_and_called_passes(extension: &str) -> CheckResult {
        let case = Self::named_extension(extension)?;
        if !CoverageProject::available(case.program) {
            eprintln!(
                "skipping client {extension}: {} is unavailable",
                case.program
            );
            return Ok(());
        }
        let root = tempfile::tempdir()?;
        case.project(root.path(), case.named)?;
        let named = CoverageProject::test(root.path())?;
        let missing = format!("missing  {}", case.method);
        assert!(!named.passed, "{extension}: {}", named.report);
        assert!(
            named.report.contains(&missing),
            "{extension}: {}",
            named.report
        );
        assert!(
            named.report.contains(CoverageProject::UNCALLED_METHODS),
            "{extension}: {}",
            named.report
        );
        case.project(root.path(), case.called)?;
        let called = CoverageProject::test(root.path())?;
        let first = format!(
            "called   {} (first by CounterServiceTest.{})",
            case.method, case.case
        );
        assert!(called.passed, "{extension}: {}", called.report);
        assert!(
            called.report.contains(&first),
            "{extension}: {}",
            called.report
        );
        Ok(())
    }
}

fn named_method_fails_and_called_method_passes(extension: &str) {
    let outcome = NamedMethod::named_fails_and_called_passes(extension);
    assert!(outcome.is_ok(), "{extension}: {outcome:?}");
}

one_test_per_case!(
    a_method_a_client_case_only_names_fails_coverage_and_a_called_method_passes,
    named_method_fails_and_called_method_passes,
    all NamedMethod::CASES.map(|case| case.extension),
    [
        javascript => "js",
        typescript => "ts",
        ruby => "rb",
        dart => "dart",
        rust => "rs",
        csharp => "cs",
        go => "go",
        swift => "swift",
        kotlin => "kt",
        python => "py",
        java => "java",
        cpp => "hpp",
    ]
);

struct ImportedUtility;

impl ImportedUtility {
    const JAVASCRIPT: &'static str = "js";
    const TYPESCRIPT: &'static str = "ts";
    const EXTENSIONS: [&'static str; 2] = [Self::JAVASCRIPT, Self::TYPESCRIPT];
    const EXTENSION_MARK: &'static str = "EXT";
    const RUNTIME: &'static str = "node";
    const UTILITY: &'static str = "export class PriceUtils {\n  static label(cents) {\n    return `${cents}`\n  }\n\n  static unused() {\n    return 0\n  }\n}\n";
    const SETUP: &'static str =
        "@TestSetup\nclass BasketTestSetup {\n  static configure() { return {}; }\n}\n";
    const SERVICE: &'static str = "import { PriceUtils } from '/shared/utils/PriceUtils.EXT';\n\n@Service\nexport default class BasketService {\n  total() {\n    return PriceUtils.label(2)\n  }\n}\n";
    const UNIT: &'static str = "@Test(BasketTestSetup, {\"partition\":\"tests\"})\nexport default class BasketServiceTest {\n  async testTotal() {\n    Assert.equals('2', this.construct(BasketService).total(), 'priced')\n  }\n}\n";
    const CALLED_LABEL: &'static str = "called   label (first by BasketServiceTest.testTotal)";
    const MISSING_UNUSED: &'static str = "missing  unused";

    fn project(root: &Path, extension: &str) -> CheckResult {
        let files = [
            ("client/shared/utils/PriceUtils", Self::UTILITY),
            ("client/tests/BasketTestSetup", Self::SETUP),
            ("client/services/BasketService", Self::SERVICE),
            ("client/tests/BasketServiceTest", Self::UNIT),
        ];
        for (relative, source) in files {
            CoverageProject::write(
                root,
                &format!("{relative}.{extension}"),
                &source.replace(Self::EXTENSION_MARK, extension),
            )?;
        }
        Ok(())
    }

    fn records_the_utility(extension: &str) -> CheckResult {
        if !CoverageProject::available(Self::RUNTIME) {
            eprintln!("skipping the imported utility check: node is unavailable");
            return Ok(());
        }
        let root = tempfile::tempdir()?;
        Self::project(root.path(), extension)?;
        let tested = CoverageProject::test(root.path())?;
        let utility = format!("PriceUtils (client/shared/utils/PriceUtils.{extension})");
        assert!(!tested.passed, "{extension}: {}", tested.report);
        assert!(
            tested.report.contains(&utility),
            "{extension}: {}",
            tested.report
        );
        assert!(
            tested.report.contains(Self::CALLED_LABEL),
            "{extension}: {}",
            tested.report
        );
        assert!(
            tested.report.contains(Self::MISSING_UNUSED),
            "{extension}: {}",
            tested.report
        );
        Ok(())
    }
}

fn records_a_shared_utility(extension: &str) {
    let outcome = ImportedUtility::records_the_utility(extension);
    assert!(outcome.is_ok(), "{extension}: {outcome:?}");
}

one_test_per_case!(
    coverage_records_a_shared_utility_that_a_service_imports,
    records_a_shared_utility,
    all ImportedUtility::EXTENSIONS,
    [
        javascript => ImportedUtility::JAVASCRIPT,
        typescript => ImportedUtility::TYPESCRIPT,
    ]
);

#[test]
fn a_failed_test_run_writes_a_record_that_is_not_successful() -> CheckResult {
    let case = NamedMethod::javascript();
    if !CoverageProject::available(case.program) {
        eprintln!("skipping the failed record check: node is unavailable");
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    case.project(root.path(), NamedMethod::JAVASCRIPT_FAILING_CHECK)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(!tested.passed, "{}", tested.report);
    assert!(
        tested.report.contains(CoverageProject::FAILED_TESTS),
        "{}",
        tested.report
    );
    assert_eq!(
        CoverageProject::first_case(root.path(), CoverageProject::COVERED_METHOD)?.as_deref(),
        Some(CoverageProject::FIRST_CASE)
    );
    assert_eq!(
        CoverageProject::record_successful(root.path())?,
        Some(false)
    );
    Ok(())
}
