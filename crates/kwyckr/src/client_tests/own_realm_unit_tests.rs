#![allow(clippy::expect_used)]

use super::unit_tool::UnitTool;
use crate::one_test_per_case::one_test_per_case;
use std::path::Path;

struct RealmUnit {
    extension: &'static str,
    tool: UnitTool,
    setup: &'static str,
    service: Option<&'static str>,
    model: Option<&'static str>,
    unit: &'static str,
}

impl RealmUnit {
    const VERSION: &'static str = "--version";
    const NODE: &'static str = "node";
    const DOTNET: &'static str = "dotnet";
    const UNIT_NAME: &'static str = "CatalogServiceTest";
    const FAILING_CASE: &'static str = "testReportsAFailure";
    const CONTEXT_CASE: &'static str = "testHasAContext";
    const SCRIPT_SETUP: &'static str =
        "@TestSetup()\nclass CatalogTestSetup {\n  static configure() { return {}; }\n}\n";
    const UNITS: [Self; 8] = [
        Self {
            extension: "ts",
            tool: UnitTool::Program {
                name: Self::NODE,
                flag: Self::VERSION,
            },
            setup: Self::SCRIPT_SETUP,
            service: None,
            model: None,
            unit: "@Test(CatalogTestSetup)\nexport default class CatalogServiceTest {\n  async testHasAContext() {\n    Assert.isTrue(Boolean(this.behaviors), 'the case has a context');\n  }\n  async testReportsAFailure() {\n    Assert.isTrue(false, 'this case is meant to fail');\n  }\n}\n",
        },
        Self {
            extension: "js",
            tool: UnitTool::Program {
                name: Self::NODE,
                flag: Self::VERSION,
            },
            setup: Self::SCRIPT_SETUP,
            service: Some(
                "@Service()\nexport default class CatalogService {\n  title = 'Catalog';\n  double(value) { return value * 2; }\n}\n",
            ),
            model: None,
            unit: "@Test(CatalogTestSetup, {\"partition\":\"tests\"})\n@UseProfiles(\"test\")\nexport default class CatalogServiceTest {\n  async testUsesAClientRole() {\n    Assert.equals(8, new CatalogService().double(4));\n  }\n  async testHasAContext() {\n    Assert.isTrue(Boolean(this.behaviors), 'the case has a context');\n  }\n  async testReportsAFailure() {\n    Assert.isTrue(false, 'this case is meant to fail');\n  }\n}\n",
        },
        Self {
            extension: "kt",
            tool: UnitTool::Program {
                name: "kotlinc",
                flag: "-version",
            },
            setup: "@TestSetup\nclass CatalogTestSetup {\n    companion object {\n        fun configure(execution: Behaviors.Execution): Behaviors.Configuration = Behaviors.Configuration()\n    }\n}\n",
            service: None,
            model: None,
            unit: "@Test(CatalogTestSetup::class, {\"partition\":\"tests\"})\nclass CatalogServiceTest {\n    fun testHasAContext() {\n        Assert.isTrue(behaviors != null, \"the case has a context\")\n    }\n    fun testReportsAFailure() {\n        Assert.isTrue(false, \"this case is meant to fail\")\n    }\n}\n",
        },
        Self {
            extension: "cs",
            tool: UnitTool::Program {
                name: Self::DOTNET,
                flag: Self::VERSION,
            },
            setup: "[TestSetup]\npublic sealed class CatalogTestSetup {\n    public static BehaviorAdapters configure(BehaviorExecution execution) { return new BehaviorAdapters(); }\n}\n",
            service: None,
            model: None,
            unit: "[Test(typeof(CatalogTestSetup), {\"partition\":\"tests\"})]\nsealed class CatalogServiceTest {\n    void testHasAContext() {\n        Assert.isTrue(this.behaviors != null, \"the case has a context\");\n    }\n    void testReportsAFailure() {\n        Assert.isTrue(false, \"this case is meant to fail\");\n    }\n}\n",
        },
        Self {
            extension: "fs",
            tool: UnitTool::Program {
                name: Self::DOTNET,
                flag: Self::VERSION,
            },
            setup: "[<TestSetup>]\ntype CatalogTestSetup() =\n    static member configure(execution: BehaviorExecution) : BehaviorAdapters =\n        BehaviorAdapters()\n",
            service: Some(
                "[<Service>]\ntype CatalogService() =\n    member val Title = \"Catalog\" with get, set\n\n    member this.Double(value: int) : int =\n        value * 2\n",
            ),
            model: None,
            unit: "[<Test(typeof<CatalogTestSetup>, {\"partition\":\"tests\"})>]\ntype CatalogServiceTest() =\n    member this.testUsesAService() : unit =\n        Assert.equals(8, CatalogService().Double(4))\n\n    member this.testHasAContext() : unit =\n        Assert.isTrue(not (isNull this.behaviors), \"the case has a context\")\n\n    member this.testReportsAFailure() : unit =\n        Assert.isTrue(false, \"this case is meant to fail\")\n",
        },
        Self {
            extension: "rs",
            tool: UnitTool::Program {
                name: "rustc",
                flag: Self::VERSION,
            },
            setup: "#[TestSetup()]\nstruct CatalogTestSetup {}\nimpl CatalogTestSetup {\n    fn configure(_execution: &BehaviorExecution) -> BehaviorResult<BehaviorConfiguration> { Ok(BehaviorConfiguration::default()) }\n}\n",
            service: None,
            model: None,
            unit: "#[Test(CatalogTestSetup, {\"partition\":\"tests\"})]\nstruct CatalogServiceTest { behaviors: std::cell::RefCell<Option<BehaviorContext>> }\nimpl CatalogServiceTest {\n    fn new() -> Self { Self { behaviors: std::cell::RefCell::new(None) } }\n    fn testHasAContext(&self) {\n        Assert::is_true_with_message(self.behaviors.borrow().is_some(), \"the case has a context\");\n    }\n    fn testReportsAFailure(&self) {\n        Assert::is_true_with_message(false, \"this case is meant to fail\");\n    }\n}\n",
        },
        Self {
            extension: "dart",
            tool: UnitTool::Program {
                name: "dart",
                flag: Self::VERSION,
            },
            setup: "@TestSetup()\nclass CatalogTestSetup {\n  static BehaviorAdapters configure(BehaviorExecution execution) {\n    return BehaviorAdapters();\n  }\n}\n",
            service: Some(
                "import 'models/CatalogDoubled.dart';\n@Service()\nclass CatalogService {\n  @Needs()\n  final ApplicationEventPublisher applicationEventPublisher;\n  String title = 'Catalog';\n\n  int double(int value) {\n    applicationEventPublisher.publishEvent(CatalogDoubled(value));\n    return value * 2;\n  }\n}\n",
            ),
            model: Some(
                "class CatalogDoubled {\n  final int value;\n\n  const CatalogDoubled(this.value);\n}\n",
            ),
            unit: "@Test(CatalogTestSetup, {\"partition\":\"tests\"})\nclass CatalogServiceTest {\n  Future<void> testUsesAService() async {\n    final publisher = ApplicationEventPublisher();\n    Assert.equals(8, CatalogService(publisher).double(4));\n    Assert.equals(1, publisher.published.length, 'one publication');\n  }\n  Future<void> testHasAContext() async {\n    Assert.isTrue(behaviors != null, 'the case has a context');\n  }\n  Future<void> testReportsAFailure() async {\n    Assert.isTrue(false, 'this case is meant to fail');\n  }\n}\n",
        },
        Self {
            extension: "swift",
            tool: UnitTool::Program {
                name: "swiftc",
                flag: Self::VERSION,
            },
            setup: "@TestSetup()\nfinal class CatalogTestSetup {\n    static func configure(_ execution: BehaviorExecution) -> BehaviorAdapters {\n        var adapters = BehaviorAdapters()\n        adapters.authorize = { _, _ in true }\n        return adapters\n    }\n}\n",
            service: None,
            model: None,
            unit: "@Test(CatalogTestSetup, {\"partition\":\"tests\"})\n@UseProfiles(\"test\")\nfinal class CatalogServiceTest {\n    func testHasAContext() async throws {\n        try Assert.isTrue(behaviors != nil, \"the case has a context\")\n    }\n    func testReportsAFailure() async throws {\n        try Assert.isTrue(false, \"this case is meant to fail\")\n    }\n}\n",
        },
    ];

    fn named(extension: &str) -> &'static Self {
        Self::UNITS
            .iter()
            .find(|unit| unit.extension == extension)
            .unwrap_or_else(|| panic!("no realm unit uses .{extension}"))
    }

    fn extensions() -> Vec<&'static str> {
        Self::UNITS.iter().map(|unit| unit.extension).collect()
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
        std::fs::write(path, source).expect("source");
    }

    fn write_when_present(root: &Path, relative: &str, source: Option<&str>) {
        if let Some(source) = source {
            Self::write(root, relative, source);
        }
    }

    fn report(&self) -> super::TestReport {
        let extension = self.extension;
        let root = tempfile::tempdir().expect("project");
        Self::write(
            root.path(),
            &format!("client/tests/CatalogTestSetup.{extension}"),
            self.setup,
        );
        Self::write_when_present(
            root.path(),
            &format!("client/services/CatalogService.{extension}"),
            self.service,
        );
        Self::write_when_present(
            root.path(),
            &format!("client/models/CatalogDoubled.{extension}"),
            self.model,
        );
        let relative = format!("client/tests/{}.{extension}", Self::UNIT_NAME);
        Self::write(root.path(), &relative, self.unit);
        super::run(root.path(), Path::new(&relative))
            .unwrap_or_else(|failure| panic!("{extension}: {failure:?}"))
    }

    fn outcomes_of(report: &super::TestReport, wanted: &str) -> Vec<bool> {
        report
            .cases
            .iter()
            .filter(|case| case.name == wanted)
            .map(|case| case.passed)
            .collect()
    }

    fn other_failed_cases(report: &super::TestReport) -> Vec<&str> {
        report
            .cases
            .iter()
            .filter(|case| case.name != Self::FAILING_CASE && !case.passed)
            .map(|case| case.name.as_str())
            .collect()
    }

    fn check(&self) {
        let extension = self.extension;
        let report = self.report();
        assert_eq!(report.unit, Self::UNIT_NAME, "{extension}");
        assert_eq!(
            Self::outcomes_of(&report, Self::FAILING_CASE),
            [false],
            "{extension}: {:?}",
            report.cases
        );
        assert_eq!(
            Self::outcomes_of(&report, Self::CONTEXT_CASE),
            [true],
            "{extension}: {:?}",
            report.cases
        );
        assert!(
            Self::other_failed_cases(&report).is_empty(),
            "{extension}: {:?}",
            report.cases
        );
    }
}

fn runs_in_its_own_realm(extension: &str) {
    let unit = RealmUnit::named(extension);
    if !unit.tool.available() {
        return;
    }
    unit.check();
}

one_test_per_case!(
    a_tac_test_unit_runs_in_its_own_realm,
    runs_in_its_own_realm,
    all RealmUnit::extensions(),
    [
        typescript => "ts",
        javascript => "js",
        kotlin => "kt",
        csharp => "cs",
        fsharp => "fs",
        rust => "rs",
        dart => "dart",
        swift => "swift",
    ]
);
