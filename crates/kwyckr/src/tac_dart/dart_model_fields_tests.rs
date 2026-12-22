#![allow(clippy::expect_used)]

use crate::program_probe::ProgramProbe;
use crate::{BuildOptions, WebCompiler};
use std::path::Path;

struct DartShop;

impl DartShop {
    const FILES: [(&'static str, &'static str); 5] = [
        ("client/pages/view.html", "<shop-view hydrate=\"load\" />\n"),
        (
            "client/components/shop/view/view.html",
            "<p>{shop.product.name} by {shop.product.maker.name}</p>\n<loop :for=\"item of shop.products\">\n  <button on:click=\"shop.choose(item)\">{item.name} from {item.maker.name}</button>\n</loop>\n<p>{shop.picked}</p>\n",
        ),
        (
            "client/models/Maker.dart",
            "class Maker {\n  final String name;\n\n  const Maker(this.name);\n}\n",
        ),
        (
            "client/models/Product.dart",
            "import 'Maker.dart';\n\nclass Product {\n  final String name;\n  final Maker maker;\n\n  const Product(this.name, this.maker);\n}\n",
        ),
        (
            "client/services/ShopService.dart",
            "import 'models/Maker.dart';\nimport 'models/Product.dart';\n\n@Service\nclass ShopService {\n  String picked = '';\n  Product product = const Product('Anvil', Maker('Acme'));\n  List<Product> products = [const Product('Rope', Maker('Knots'))];\n\n  void choose(Product product) => picked = product.maker.name;\n}\n",
        ),
    ];
    const MODULE: &'static str = "dist/.tachyon/services/ShopService.js";
    const FIELDS: &'static str = "const fields = [\"picked\",\"product\",\"products\"]";

    fn dart_available() -> bool {
        let found = ProgramProbe::answers("dart", "--version");
        if !found {
            eprintln!("skipping: dart is unavailable");
        }
        found
    }

    fn write(root: &Path) {
        for (relative, source) in Self::FILES {
            let target = root.join(relative);
            std::fs::create_dir_all(target.parent().expect("parent")).expect("folders");
            std::fs::write(target, source).expect("source");
        }
    }

    fn service_module() -> String {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path());
        let options = BuildOptions {
            output_directory: root.path().join("dist"),
            ..BuildOptions::default()
        };
        WebCompiler::build(root.path(), &options).expect("the Dart shop builds");
        std::fs::read_to_string(root.path().join(Self::MODULE)).expect("the Dart service module")
    }
}

#[test]
fn a_dart_service_lists_its_model_and_list_of_models_fields_for_the_view() {
    if !DartShop::dart_available() {
        return;
    }
    let module = DartShop::service_module();
    assert!(module.contains(DartShop::FIELDS), "{module}");
}
