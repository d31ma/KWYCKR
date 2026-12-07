#![allow(clippy::expect_used)]

use crate::required_toolchain::RequiredToolchain;
use std::fmt::Write as _;
use std::path::Path;

struct CheckedOrders;

impl CheckedOrders {
    const UNIT: &'static str = "client/tests/OrderServiceTest.fs";

    const FILES: [(&'static str, &'static str); 3] = [
        (
            "client/models/OrderInput.fs",
            "[<Checked>]\ntype OrderInput() =\n    [<NotEmpty>]\n    [<Length({\"min\":2,\"max\":8})>]\n    member val name : BehaviorJSON = BehaviorJSON.Parse(\"null\") with get, set\n\n    [<Required>]\n    [<Min(1)>]\n    [<Max(9)>]\n    member val level : BehaviorJSON = BehaviorJSON.Parse(\"null\") with get, set\n",
        ),
        (
            "client/services/OrderService.fs",
            "[<Service>]\ntype OrderService() =\n    member this.accept([<Check(typeof<OrderInput>)>] order: BehaviorJSON) : BehaviorJSON = order\n",
        ),
        (
            "client/tests/OrderTestSetup.fs",
            "[<TestSetup>]\ntype OrderTestSetup() =\n    static member configure(execution: BehaviorExecution) : BehaviorAdapters =\n        BehaviorAdapters()\n",
        ),
    ];

    const UNIT_START: &'static str = "[<Test(typeof<OrderTestSetup>, {\"partition\":\"tests\"})>]\ntype OrderServiceTest() =\n    member this.outcome(input: string) : string =\n        try\n            let order = BehaviorJSON.Parse(input)\n            let answered = OrderService().accept(order)\n            if answered.ToString() = order.ToString() then \"accepted\" else answered.ToString()\n        with :? BehaviorError as error -> error.Code + \":\" + error.Path\n";

    const ACCEPTED: &'static str = "accepted";

    const CASES: [(&'static str, &'static str, &'static str); 16] = [
        (
            "testEveryRuleHolds",
            r#"{"name":"ab","level":3}"#,
            Self::ACCEPTED,
        ),
        (
            "testLengthAcceptsTheMaximum",
            r#"{"name":"abcdefgh","level":5}"#,
            Self::ACCEPTED,
        ),
        (
            "testMinAcceptsTheBound",
            r#"{"name":"order","level":1}"#,
            Self::ACCEPTED,
        ),
        (
            "testMaxAcceptsTheBound",
            r#"{"name":"order","level":9}"#,
            Self::ACCEPTED,
        ),
        (
            "testUnknownFieldsStay",
            r#"{"name":"order","level":2,"sku":"A-1"}"#,
            Self::ACCEPTED,
        ),
        (
            "testCheckedRefusesAList",
            r#"[{"name":"order","level":2}]"#,
            "validation:$.object",
        ),
        (
            "testRequiredRefusesAMissingValue",
            r#"{"name":"order"}"#,
            "validation:level.notNull",
        ),
        (
            "testRequiredRefusesNull",
            r#"{"name":"order","level":null}"#,
            "validation:level.notNull",
        ),
        (
            "testNotEmptyRefusesAMissingValue",
            r#"{"level":3}"#,
            "validation:name.notBlank",
        ),
        (
            "testNotEmptyRefusesAnEmptyText",
            r#"{"name":"","level":3}"#,
            "validation:name.notBlank",
        ),
        (
            "testNotEmptyRefusesBlankText",
            r#"{"name":"   ","level":3}"#,
            "validation:name.notBlank",
        ),
        (
            "testLengthRefusesAShortText",
            r#"{"name":"a","level":3}"#,
            "validation:name.size",
        ),
        (
            "testLengthRefusesALongText",
            r#"{"name":"abcdefghi","level":3}"#,
            "validation:name.size",
        ),
        (
            "testMinRefusesASmallerNumber",
            r#"{"name":"order","level":0}"#,
            "validation:level.min",
        ),
        (
            "testMaxRefusesALargerNumber",
            r#"{"name":"order","level":10}"#,
            "validation:level.max",
        ),
        (
            "testMinRefusesAText",
            r#"{"name":"order","level":"3"}"#,
            "validation:level.min",
        ),
    ];

    fn quoted(text: &str) -> String {
        serde_json::Value::String(text.to_owned()).to_string()
    }

    fn unit() -> String {
        let mut unit = String::from(Self::UNIT_START);
        for (name, input, expected) in Self::CASES {
            let _ = write!(
                unit,
                "\n    member this.{name}() : unit =\n        Assert.equals({}, this.outcome({}))\n",
                Self::quoted(expected),
                Self::quoted(input)
            );
        }
        unit
    }

    fn write(root: &Path) {
        let unit = Self::unit();
        let files = Self::FILES
            .iter()
            .copied()
            .chain([(Self::UNIT, unit.as_str())]);
        for (relative, source) in files {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
            std::fs::write(path, source).expect("source");
        }
    }

    fn report() -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path());
        super::run(root.path(), Path::new(Self::UNIT))
            .unwrap_or_else(|failure| panic!("F# Tac unit: {failure}"))
    }

    fn case_names(report: &super::TestReport) -> Vec<&str> {
        report.cases.iter().map(|case| case.name.as_str()).collect()
    }

    fn expected_names() -> Vec<&'static str> {
        Self::CASES.iter().map(|(name, _, _)| *name).collect()
    }

    fn failed(report: &super::TestReport) -> Vec<&super::TestCase> {
        report.cases.iter().filter(|case| !case.passed).collect()
    }
}

#[test]
fn a_tac_fsharp_service_checks_its_input_against_a_checked_model() {
    if !RequiredToolchain::answers("dotnet", "--version") {
        return;
    }
    let report = CheckedOrders::report();
    assert_eq!(report.unit, "OrderServiceTest");
    assert_eq!(
        CheckedOrders::case_names(&report),
        CheckedOrders::expected_names()
    );
    let failed = CheckedOrders::failed(&report);
    assert!(failed.is_empty(), "{failed:?}");
}
