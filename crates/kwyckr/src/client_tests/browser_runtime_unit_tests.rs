#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use std::path::Path;
use std::process::Command;

struct BrowserUnit;

impl BrowserUnit {
    const RUNTIMES: [&'static str; 3] = ["node", "bun", "deno"];
    const RELATIVE: &'static str = "client/tests/BasketServiceTest.js";
    const CASES: [&'static str; 1] = ["testTotalAddsTax"];
    const FILES: [(&'static str, &'static str); 3] = [
        (
            "client/shared/scripts/pricing.js",
            "export const withTax = (amount) => Math.round(amount * 1.2)\n",
        ),
        (
            "client/setups/ShopSetup.js",
            "@Setup\nclass ShopSetup {\n  static configure() { return {} }\n}\n",
        ),
        (
            "client/services/BasketService.js",
            "import { withTax } from '/shared/scripts/pricing.js'\n@Service()\nexport default class BasketService {\n  total(amount) { return withTax(amount) }\n}\n",
        ),
    ];
    const UNIT: &'static str = "@Test(ShopSetup, {\"partition\":\"tests\"})\nexport default class BasketServiceTest {\n  async testTotalAddsTax() {\n    Assert.equals(12, new BasketService().total(10))\n  }\n}\n";

    fn installed(runtime: &str) -> bool {
        Command::new(runtime)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn installed_runtimes() -> Vec<&'static str> {
        Self::RUNTIMES
            .into_iter()
            .filter(|runtime| Self::installed(runtime))
            .collect()
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
        std::fs::write(path, source).expect("source");
    }

    fn report(runtime: &str) -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in Self::FILES {
            Self::write(root.path(), relative, source);
        }
        Self::write(root.path(), Self::RELATIVE, Self::UNIT);
        super::run_with(
            root.path(),
            Path::new(Self::RELATIVE),
            Some(Path::new(runtime)),
        )
        .unwrap_or_else(|failure| panic!("{runtime}: {failure:?}"))
    }

    fn passed_cases(report: &super::TestReport) -> Vec<&str> {
        report
            .cases
            .iter()
            .filter(|case| case.passed)
            .map(|case| case.name.as_str())
            .collect()
    }
}

fn runs_a_browser_unit_on(runtime: &str) {
    if !BrowserUnit::installed(runtime) {
        eprintln!("skipping {runtime}: it is unavailable");
        return;
    }
    let report = BrowserUnit::report(runtime);
    assert_eq!(
        BrowserUnit::passed_cases(&report),
        BrowserUnit::CASES,
        "{runtime}: {:?}",
        report.cases
    );
    assert_eq!(report.cases.len(), BrowserUnit::CASES.len(), "{runtime}");
}

one_test_per_case!(
    every_javascript_runtime_runs_a_browser_unit,
    runs_a_browser_unit_on,
    all BrowserUnit::RUNTIMES,
    [
        node => "node",
        bun => "bun",
        deno => "deno",
    ]
);

#[test]
fn at_least_one_javascript_runtime_is_installed() {
    assert!(
        !BrowserUnit::installed_runtimes().is_empty(),
        "no JavaScript runtime is installed"
    );
}
