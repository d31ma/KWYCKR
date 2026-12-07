#![allow(clippy::expect_used)]

use crate::required_toolchain::RequiredToolchain;
use std::path::Path;

struct DartInjectedUnit;

impl DartInjectedUnit {
    const RELATIVE: &'static str = "client/tests/CheckoutServiceTest.dart";
    const FILES: [(&'static str, &'static str); 3] = [
        (
            "client/services/BasketService.dart",
            "@Service()\nclass BasketService {\n  int count = 0;\n\n  int add(int by) => count += by;\n}\n",
        ),
        (
            "client/services/CheckoutService.dart",
            "@Service()\nclass CheckoutService {\n  late BasketService basket;\n  late TacService shop;\n\n  int buy() => basket.add(2);\n\n  Future<Object?> restock() => shop.invoke('restock', [3]);\n}\n",
        ),
        (
            "client/setups/ShopSetup.dart",
            "@Setup()\nclass ShopSetup {\n  static BehaviorAdapters configure(BehaviorExecution execution) {\n    return BehaviorAdapters();\n  }\n}\n",
        ),
    ];
    const UNIT: &'static str = "@Test(ShopSetup, {\"partition\":\"tests\"})\nclass CheckoutServiceTest {\n  Future<void> testBuyAddsToTheBasket() async {\n    final checkout = CheckoutService()..basket = BasketService();\n    checkout.buy();\n    Assert.equals(2, checkout.basket.count);\n  }\n\n  Future<void> testRestockCallsTheShop() async {\n    final checkout = CheckoutService()\n      ..shop = TacService({'stock': 1}, {'restock': (arguments) => 1 + (arguments.first as int)});\n    Assert.equals(4, await checkout.restock());\n  }\n}\n";
    const OUTCOMES: [(&'static str, bool); 2] = [
        ("testBuyAddsToTheBasket", true),
        ("testRestockCallsTheShop", true),
    ];

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
        std::fs::write(path, source).expect("source");
    }

    fn report() -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in Self::FILES {
            Self::write(root.path(), relative, source);
        }
        Self::write(root.path(), Self::RELATIVE, Self::UNIT);
        super::run(root.path(), Path::new(Self::RELATIVE))
            .unwrap_or_else(|failure| panic!("dart: {failure:?}"))
    }

    fn outcomes(report: &super::TestReport) -> Vec<(&str, bool)> {
        report
            .cases
            .iter()
            .map(|case| (case.name.as_str(), case.passed))
            .collect()
    }
}

#[test]
fn a_dart_unit_reaches_the_services_its_service_injects() {
    if !RequiredToolchain::answers("dart", "--version") {
        return;
    }
    let report = DartInjectedUnit::report();
    assert_eq!(
        DartInjectedUnit::outcomes(&report),
        DartInjectedUnit::OUTCOMES,
        "{:?}",
        report.cases
    );
}
