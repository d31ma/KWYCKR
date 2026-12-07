#![allow(clippy::expect_used)]

use super::unit_tool::UnitTool;
use crate::one_test_per_case::one_test_per_case;
use std::path::Path;

struct ExpectedCase {
    name: String,
    passed: bool,
    error: &'static str,
}

struct AssertedUnit {
    extension: &'static str,
    tool: UnitTool,
    setup: &'static str,
    unit: &'static str,
    names: [&'static str; 5],
    last_error: &'static str,
}

impl AssertedUnit {
    const VERSION: &'static str = "--version";
    const DOTNET: &'static str = "dotnet";
    const POSITIVE: &'static str = "a positive input ==> expected: <true> but was: <false>";
    const SHORT_POSITIVE: &'static str = "a positive input";
    const WRONG_TOTAL: &'static str = "the total ==> expected: <3> but was: <2>";
    const NOTHING_THROWN: &'static str = "Expected an error to be thrown, but nothing was thrown.";
    const UNIT_NAME: &'static str = "CatalogServiceTest";
    const NO_ERROR: &'static str = "";
    const INPUTS: [&'static str; 3] = ["1", "2", "3"];
    const ADDS: &'static str = "testAddsTwoNumbers";
    const EXPLAINS: &'static str = "testExplainsAWrongTotal";
    const KEEPS: &'static str = "testKeepsPositiveInputs";
    const CAMEL_NAMES: [&'static str; 5] = [
        Self::ADDS,
        Self::EXPLAINS,
        "testSeesAThrownError",
        "testNeedsAThrownError",
        Self::KEEPS,
    ];
    const UNITS: [Self; 9] = [
        Self {
            extension: "js",
            tool: UnitTool::Program {
                name: "node",
                flag: Self::VERSION,
            },
            setup: "@TestSetup()\nclass CatalogTestSetup {\n  static configure() { return {}; }\n}\n",
            unit: "@Test(CatalogTestSetup)\nexport default class CatalogServiceTest {\n  async testAddsTwoNumbers() {\n    Assert.equals(4, 2 + 2);\n    Assert.equals({ items: [1, 2] }, { items: [1, 2] });\n  }\n\n  async testExplainsAWrongTotal() {\n    Assert.equals(3, 1 + 1, 'the total');\n  }\n\n  async testSeesAThrownError() {\n    const error = Assert.throws(() => { throw new Error('empty name'); });\n    Assert.equals('empty name', error.message);\n    await Assert.throws(async () => Promise.reject(new Error('later')));\n  }\n\n  async testNeedsAThrownError() {\n    Assert.throws(() => 1);\n  }\n\n  @ValueSource([1, 2, -3])\n  async testKeepsPositiveInputs(value) {\n    Assert.isTrue(value > 0, 'a positive input');\n  }\n}\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::POSITIVE,
        },
        Self {
            extension: "rs",
            tool: UnitTool::Program {
                name: "rustc",
                flag: Self::VERSION,
            },
            setup: "#[TestSetup()]\nstruct CatalogTestSetup {}\nimpl CatalogTestSetup {\n    fn configure(_execution: &BehaviorExecution) -> BehaviorResult<BehaviorConfiguration> { Ok(BehaviorConfiguration::default()) }\n}\n",
            unit: "#[Test(CatalogTestSetup)]\nstruct CatalogServiceTest { behaviors: std::cell::RefCell<Option<BehaviorContext>> }\nimpl CatalogServiceTest {\n    fn new() -> Self { Self { behaviors: std::cell::RefCell::new(None) } }\n    fn testAddsTwoNumbers(&self) {\n        Assert::equals(4, 2 + 2);\n        assert_eq!(String::from(\"ok\"), \"ok\");\n    }\n    fn testExplainsAWrongTotal(&self) {\n        Assert::equals_with_message(3, 1 + 1, \"the total\");\n    }\n    fn testSeesAnError(&self) -> BehaviorResult<BehaviorValue> {\n        Assert::throws(|| -> BehaviorResult<()> { Err(BehaviorError::new(\"adapter\", \"empty name\")) });\n        Assert::throws(|| -> Result<(), String> { panic!(\"stopped\") });\n        Ok(BehaviorValue::Null)\n    }\n    fn testNeedsAnError(&self) {\n        Assert::throws(|| -> Result<i32, String> { Ok(1) });\n    }\n    #[ValueSource([1, 2, -3])]\n    fn testKeepsPositiveInputs(&self, value: i64) {\n        assert!(value > 0, \"a positive input\");\n    }\n}\n",
            names: [
                Self::ADDS,
                Self::EXPLAINS,
                "testSeesAnError",
                "testNeedsAnError",
                Self::KEEPS,
            ],
            last_error: Self::SHORT_POSITIVE,
        },
        Self {
            extension: "kt",
            tool: UnitTool::Program {
                name: "kotlinc",
                flag: "-version",
            },
            setup: "@TestSetup\nclass CatalogTestSetup {\n    companion object {\n        fun configure(execution: Behaviors.Execution): Behaviors.Configuration = Behaviors.Configuration()\n    }\n}\n",
            unit: "@Test(CatalogTestSetup::class)\nclass CatalogServiceTest {\n    fun testAddsTwoNumbers() {\n        Assert.equals(4, 2 + 2)\n        Assert.equals(4L, 2 + 2)\n        check(2 + 2 == 4)\n    }\n    fun testExplainsAWrongTotal() {\n        Assert.equals(3, 1 + 1, \"the total\")\n    }\n    fun testSeesAThrownError() {\n        val error = Assert.throws { \"x\".toInt() }\n        Assert.isTrue(error is NumberFormatException)\n    }\n    fun testNeedsAThrownError() {\n        Assert.throws { \"1\".toInt() }\n    }\n    @ValueSource([1, 2, -3])\n    fun testKeepsPositiveInputs(value: Int) {\n        require(value > 0) { \"a positive input\" }\n    }\n}\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::SHORT_POSITIVE,
        },
        Self {
            extension: "cs",
            tool: UnitTool::Program {
                name: Self::DOTNET,
                flag: Self::VERSION,
            },
            setup: "[TestSetup]\npublic sealed class CatalogTestSetup {\n    public static BehaviorAdapters configure(BehaviorExecution execution) { return new BehaviorAdapters(); }\n}\n",
            unit: "[Test(typeof(CatalogTestSetup), {\"partition\":\"tests\"})]\nsealed class CatalogServiceTest {\n    void testAddsTwoNumbers() {\n        Assert.equals(4, 2 + 2);\n        Assert.equals(4L, 2 + 2);\n        Assert.equals(new List<int> { 1, 2 }, new[] { 1, 2 });\n    }\n    void testExplainsAWrongTotal() {\n        Assert.equals(3, 1 + 1, \"the total\");\n    }\n    void testSeesAThrownError() {\n        var error = Assert.throws(() => int.Parse(\"x\"));\n        Assert.isTrue(error is FormatException);\n        Assert.throws(async () => { await Task.Yield(); throw new InvalidOperationException(\"later\"); });\n    }\n    void testNeedsAThrownError() {\n        Assert.throws(() => int.Parse(\"1\"));\n    }\n    [ValueSource([1, 2, -3])]\n    void testKeepsPositiveInputs(int value) {\n        Assert.isTrue(value > 0, \"a positive input\");\n    }\n}\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::POSITIVE,
        },
        Self {
            extension: "fs",
            tool: UnitTool::Program {
                name: Self::DOTNET,
                flag: Self::VERSION,
            },
            setup: "[<TestSetup>]\ntype CatalogTestSetup() =\n    static member configure(execution: BehaviorExecution) : BehaviorAdapters =\n        BehaviorAdapters()\n",
            unit: "[<Test(typeof<CatalogTestSetup>)>]\ntype CatalogServiceTest() =\n    member this.testAddsTwoNumbers() : unit =\n        Assert.equals(4, 2 + 2)\n        Assert.equals(4L, 2 + 2)\n        Assert.equals([1; 2], [| 1; 2 |])\n\n    member this.testExplainsAWrongTotal() : unit =\n        Assert.equals(3, 1 + 1, \"the total\")\n\n    member this.testSeesAThrownError() : unit =\n        let error = Assert.throws(fun () -> int \"x\")\n        Assert.isTrue(error :? System.FormatException)\n        Assert.throws(fun () -> System.Threading.Tasks.Task.FromException(System.InvalidOperationException(\"later\"))) |> ignore\n\n    member this.testNeedsAThrownError() : unit =\n        Assert.throws(fun () -> int \"1\") |> ignore\n\n    [<ValueSource([1, 2, -3])>]\n    member this.testKeepsPositiveInputs(value: int) : unit =\n        Assert.isTrue(value > 0, \"a positive input\")\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::POSITIVE,
        },
        Self {
            extension: "go",
            tool: UnitTool::Program {
                name: "go",
                flag: "version",
            },
            setup: "// @TestSetup\ntype CatalogTestSetup struct{}\n\nfunc (CatalogTestSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {\n\treturn &BehaviorConfiguration{}, nil\n}\n",
            unit: "import \"errors\"\n\n// @Test(CatalogTestSetup)\ntype CatalogServiceTest struct {\n\tbehaviors *BehaviorContext\n}\n\nfunc (test *CatalogServiceTest) TestAddsTwoNumbers() {\n\tAssert.Equals(4, 2+2)\n\tAssert.Equals(int64(4), 2+2)\n\tAssert.Equals([]int{1, 2}, []int{1, 2})\n}\n\nfunc (test *CatalogServiceTest) TestExplainsAWrongTotal() {\n\tAssert.Equals(3, 1+1, \"the total\")\n}\n\nfunc (test *CatalogServiceTest) TestSeesAnError() error {\n\terr := Assert.Throws(func() error { return errors.New(\"empty name\") })\n\tAssert.Equals(\"empty name\", err.Error())\n\tAssert.Throws(func() error { panic(\"stopped\") })\n\treturn nil\n}\n\nfunc (test *CatalogServiceTest) TestNeedsAnError() {\n\tAssert.Throws(func() error { return nil })\n}\n\n// @ValueSource([1, 2, -3])\nfunc (test *CatalogServiceTest) TestKeepsPositiveInputs(value int) {\n\tAssert.IsTrue(value > 0, \"a positive input\")\n}\n",
            names: [
                "TestAddsTwoNumbers",
                "TestExplainsAWrongTotal",
                "TestSeesAnError",
                "TestNeedsAnError",
                "TestKeepsPositiveInputs",
            ],
            last_error: Self::POSITIVE,
        },
        Self {
            extension: "rb",
            tool: UnitTool::Program {
                name: "ruby",
                flag: Self::VERSION,
            },
            setup: "#[TestSetup]\nclass CatalogTestSetup\n  def self.configure(execution)\n    {}\n  end\nend\n",
            unit: "#[Test(CatalogTestSetup)]\nclass CatalogServiceTest\n  def test_adds_two_numbers\n    Assert.equals(4, 2 + 2)\n    Assert.equals({ \"items\" => [1, 2] }, { \"items\" => [1, 2] })\n  end\n\n  def test_explains_a_wrong_total\n    Assert.equals(3, 1 + 1, \"the total\")\n  end\n\n  def test_sees_a_raised_error\n    error = Assert.throws { Integer(\"x\") }\n    Assert.is_true(error.is_a?(ArgumentError))\n  end\n\n  def test_needs_a_raised_error\n    Assert.throws { 1 }\n  end\n\n  #[ValueSource([1, 2, -3])]\n  def test_keeps_positive_inputs(value)\n    Assert.is_true(value > 0, \"a positive input\")\n  end\nend\n",
            names: [
                "test_adds_two_numbers",
                "test_explains_a_wrong_total",
                "test_sees_a_raised_error",
                "test_needs_a_raised_error",
                "test_keeps_positive_inputs",
            ],
            last_error: Self::POSITIVE,
        },
        Self {
            extension: "dart",
            tool: UnitTool::Program {
                name: "dart",
                flag: Self::VERSION,
            },
            setup: "@TestSetup\nclass CatalogTestSetup {\n  static BehaviorAdapters configure(BehaviorExecution execution) {\n    return BehaviorAdapters();\n  }\n}\n",
            unit: "@Test(CatalogTestSetup)\nclass CatalogServiceTest {\n  Future<void> testAddsTwoNumbers() async {\n    Assert.equals(4, 2 + 2);\n    Assert.equals({'items': [1, 2]}, {'items': [1, 2]});\n    assert(2 + 2 == 4);\n  }\n\n  Future<void> testExplainsAWrongTotal() async {\n    Assert.equals(3, 1 + 1, 'the total');\n  }\n\n  Future<void> testSeesAThrownError() async {\n    final error = await Assert.throws(() => int.parse('x'));\n    Assert.isTrue(error is FormatException);\n    await Assert.throws(() async => throw StateError('later'));\n  }\n\n  Future<void> testNeedsAThrownError() async {\n    await Assert.throws(() => 1);\n  }\n\n  @ValueSource([1, 2, -3])\n  Future<void> testKeepsPositiveInputs(int value) async {\n    assert(value > 0, 'a positive input');\n  }\n}\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::SHORT_POSITIVE,
        },
        Self {
            extension: "swift",
            tool: UnitTool::Program {
                name: "swiftc",
                flag: Self::VERSION,
            },
            setup: "@TestSetup\nfinal class CatalogTestSetup {\n  static func configure(_ execution: BehaviorExecution) -> BehaviorAdapters {\n    BehaviorAdapters()\n  }\n}\n",
            unit: "@Test(CatalogTestSetup)\nfinal class CatalogServiceTest {\n  func testAddsTwoNumbers() async throws {\n    try Assert.equals(4, 2 + 2)\n    try Assert.equals([1, 2], [1, 2])\n    precondition(2 + 2 == 4)\n  }\n\n  func testExplainsAWrongTotal() async throws {\n    try Assert.equals(3, 1 + 1, \"the total\")\n  }\n\n  func testSeesAThrownError() async throws {\n    let error = try await Assert.throws { throw BehaviorError(\"EMPTY_NAME\") }\n    try Assert.isTrue(error is BehaviorError)\n  }\n\n  func testNeedsAThrownError() async throws {\n    try await Assert.throws {}\n  }\n\n  @ValueSource([1, 2, -3])\n  func testKeepsPositiveInputs(_ value: Int) async throws {\n    try Assert.isTrue(value > 0, \"a positive input\")\n  }\n}\n",
            names: Self::CAMEL_NAMES,
            last_error: Self::POSITIVE,
        },
    ];

    fn named(extension: &str) -> &'static Self {
        Self::UNITS
            .iter()
            .find(|unit| unit.extension == extension)
            .unwrap_or_else(|| panic!("no asserted unit uses .{extension}"))
    }

    fn extensions() -> Vec<&'static str> {
        Self::UNITS.iter().map(|unit| unit.extension).collect()
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
        std::fs::write(path, source).expect("source");
    }

    fn report(&self) -> super::TestReport {
        let extension = self.extension;
        let root = tempfile::tempdir().expect("project");
        Self::write(
            root.path(),
            &format!("client/tests/CatalogTestSetup.{extension}"),
            self.setup,
        );
        let relative = format!("client/tests/{}.{extension}", Self::UNIT_NAME);
        Self::write(root.path(), &relative, self.unit);
        super::run(root.path(), Path::new(&relative))
            .unwrap_or_else(|failure| panic!("tac {extension}: {failure:?}"))
    }

    fn input_case(method: &str, input: &str, passed: bool, error: &'static str) -> ExpectedCase {
        ExpectedCase {
            name: format!("{method}[{input}]"),
            passed,
            error,
        }
    }

    fn plain_case(name: &str, passed: bool, error: &'static str) -> ExpectedCase {
        ExpectedCase {
            name: name.to_owned(),
            passed,
            error,
        }
    }

    fn expected(&self) -> [ExpectedCase; 7] {
        let [adds, explains, sees, needs, positive] = self.names;
        let [first, second, third] = Self::INPUTS;
        [
            Self::plain_case(adds, true, Self::NO_ERROR),
            Self::plain_case(explains, false, Self::WRONG_TOTAL),
            Self::plain_case(sees, true, Self::NO_ERROR),
            Self::plain_case(needs, false, Self::NOTHING_THROWN),
            Self::input_case(positive, first, true, Self::NO_ERROR),
            Self::input_case(positive, second, true, Self::NO_ERROR),
            Self::input_case(positive, third, false, self.last_error),
        ]
    }

    fn names_of(report: &super::TestReport) -> Vec<&str> {
        report.cases.iter().map(|case| case.name.as_str()).collect()
    }

    fn mismatches(report: &super::TestReport, expected: &[ExpectedCase]) -> Vec<String> {
        report
            .cases
            .iter()
            .zip(expected)
            .filter(|(case, wanted)| !Self::matches(case, wanted))
            .map(|(case, _)| format!("{}: {:?}", case.name, case.error))
            .collect()
    }

    fn matches(case: &super::TestCase, wanted: &ExpectedCase) -> bool {
        let error = case.error.as_deref().unwrap_or_default();
        case.passed == wanted.passed && error.contains(wanted.error)
    }

    fn check(&self) {
        let label = format!("tac {}", self.extension);
        let report = self.report();
        let expected = self.expected();
        let wanted: Vec<&str> = expected.iter().map(|case| case.name.as_str()).collect();
        assert_eq!(
            Self::names_of(&report),
            wanted,
            "{label}: {:?}",
            report.cases
        );
        assert!(
            Self::mismatches(&report, &expected).is_empty(),
            "{label}: {:?}",
            Self::mismatches(&report, &expected)
        );
    }
}

fn asserts_and_runs_one_case_per_input(extension: &str) {
    let unit = AssertedUnit::named(extension);
    if !unit.tool.available() {
        return;
    }
    unit.check();
}

one_test_per_case!(
    a_tac_unit_asserts_and_runs_one_case_per_input,
    asserts_and_runs_one_case_per_input,
    all AssertedUnit::extensions(),
    [
        javascript => "js",
        rust => "rs",
        kotlin => "kt",
        csharp => "cs",
        fsharp => "fs",
        go => "go",
        ruby => "rb",
        dart => "dart",
        swift => "swift",
    ]
);
