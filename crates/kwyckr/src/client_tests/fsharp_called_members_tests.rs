#![allow(clippy::expect_used)]

use crate::required_toolchain::RequiredToolchain;
use std::path::Path;

struct FsharpCalledMembers;

impl FsharpCalledMembers {
    const RELATIVE: &'static str = "client/tests/CatalogServiceTest.fs";
    const FILES: [(&'static str, &'static str); 3] = [
        (
            "client/services/CatalogService.fs",
            "[<Service>]\ntype CatalogService() =\n    member this.Total() : int = 2\n\n    member this.Load(name: string) : string =\n        let trimmed = name.Trim()\n        trimmed\n\n    member this.Untested() : int = 3\n",
        ),
        (
            "client/tests/CatalogTestSetup.fs",
            "[<TestSetup>]\ntype CatalogTestSetup() =\n    static member configure(execution: BehaviorExecution) : BehaviorAdapters =\n        BehaviorAdapters()\n",
        ),
        (
            Self::RELATIVE,
            "[<Test(typeof<CatalogTestSetup>)>]\ntype CatalogServiceTest() =\n    member this.testTotals() : unit =\n        Assert.equals(2, CatalogService().Total())\n\n    member this.testLoads() : unit =\n        Assert.equals(\"x\", CatalogService().Load(\" x \"))\n",
        ),
    ];
    const EXPECTED: [(&'static str, &'static str); 2] = [
        ("testTotals", "CatalogService.Total"),
        ("testLoads", "CatalogService.Load"),
    ];

    fn write(root: &Path) {
        for (relative, source) in Self::FILES {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, source).expect("source");
        }
    }

    fn report() -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path());
        super::run(root.path(), Path::new(Self::RELATIVE))
            .unwrap_or_else(|failure| panic!("F# Tac unit: {failure:?}"))
    }

    fn called_by_case(report: &super::TestReport) -> Vec<(String, Vec<String>)> {
        report
            .cases
            .iter()
            .map(|case| (case.name.clone(), case.called.clone()))
            .collect()
    }

    fn expected() -> Vec<(String, Vec<String>)> {
        Self::EXPECTED
            .iter()
            .map(|(case, member)| ((*case).to_owned(), vec![(*member).to_owned()]))
            .collect()
    }
}

#[test]
fn an_fsharp_tac_case_reports_the_members_it_called() {
    if !RequiredToolchain::answers("dotnet", "--version") {
        return;
    }
    let report = FsharpCalledMembers::report();
    assert_eq!(
        FsharpCalledMembers::called_by_case(&report),
        FsharpCalledMembers::expected(),
        "{:?}",
        report.cases
    );
}
