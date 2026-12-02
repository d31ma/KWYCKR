#![allow(clippy::expect_used)]

use super::dotnet_unit::DotnetUnit;
use super::fsharp_unit::FsharpUnit;
use std::path::Path;

struct DotnetUnitExit;

impl DotnetUnitExit {
    const FAILED: i32 = 1;
    const CSHARP_UNIT: &'static str = "BrokenUnit.cs";
    const CSHARP_LOWERED: &'static str = "public sealed class BrokenUnit {\n    public string POST() { throw new System.InvalidOperationException(\"broken unit\"); }\n}\n";
    const FSHARP_UNIT: &'static str = "client/tests/RefusedTest.fs";
    const FSHARP_FILES: [(&'static str, &'static str); 2] = [
        (
            "client/tests/RefusingTestSetup.fs",
            "[<TestSetup>]\n[<WhenProfile(\"test\")>]\ntype RefusingTestSetup() =\n    static member configure(execution: BehaviorExecution) : BehaviorAdapters =\n        BehaviorAdapters()\n",
        ),
        (
            "client/tests/RefusedTest.fs",
            "[<Test(typeof<RefusingTestSetup>)>]\ntype RefusedTest() =\n    member this.testNeverRuns() : unit =\n        Assert.equals(1, 1)\n",
        ),
    ];

    fn csharp_status() -> Option<i32> {
        let staging = tempfile::tempdir().expect("staging");
        let built = super::csharp_build(
            staging.path(),
            Self::CSHARP_UNIT,
            Self::CSHARP_LOWERED,
            "BrokenUnit",
        );
        built.expect("the C# unit builds");
        DotnetUnit::status(staging.path(), Self::CSHARP_UNIT)
            .expect("the C# unit starts")
            .code()
    }

    fn fsharp_status() -> Option<i32> {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in Self::FSHARP_FILES {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, source).expect("source");
        }
        let project = root.path().canonicalize().expect("project path");
        let source = std::fs::read_to_string(project.join(Self::FSHARP_UNIT)).expect("unit");
        FsharpUnit::status(
            &project,
            Path::new(Self::FSHARP_UNIT),
            &source,
            Self::FSHARP_UNIT,
        )
        .expect("the F# unit builds and starts")
        .code()
    }
}

#[test]
fn a_csharp_test_unit_that_throws_exits_with_code_one() {
    if !crate::required_toolchain::RequiredToolchain::answers("dotnet", "--version") {
        return;
    }
    assert_eq!(
        DotnetUnitExit::csharp_status(),
        Some(DotnetUnitExit::FAILED)
    );
}

#[test]
fn an_fsharp_test_unit_that_throws_exits_with_code_one() {
    if !crate::required_toolchain::RequiredToolchain::answers("dotnet", "--version") {
        return;
    }
    assert_eq!(
        DotnetUnitExit::fsharp_status(),
        Some(DotnetUnitExit::FAILED)
    );
}
