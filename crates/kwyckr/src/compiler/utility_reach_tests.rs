use std::path::Path;

struct UtilityReachTests;

impl UtilityReachTests {
    fn write(root: &Path, path: &str, source: &str) {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("folder: {failure}"));
        std::fs::write(file, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    fn composed(root: &Path, path: &str, source: &str) -> String {
        Self::write(root, path, source);
        crate::annotation_modules::assemble(root, Path::new(path), source, "tac")
            .unwrap_or_else(|failure| panic!("composition of {path}: {failure}"))
            .unwrap_or_else(|| source.to_owned())
    }

    fn project(utilities: &[(&str, &str)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        Self::write(root.path(), "client/pages/view.html", "<p>Ready</p>");
        for (path, source) in utilities {
            Self::write(root.path(), path, source);
        }
        root
    }
}

#[test]
fn a_javascript_service_holds_only_the_utilities_it_names() {
    let root = UtilityReachTests::project(&[
        (
            "client/shared/utils/PriceUtils.js",
            "class PriceUtils { static label(cents) { return TextUtils.trim('$' + cents); } }",
        ),
        (
            "client/shared/utils/TextUtils.js",
            "class TextUtils { static trim(value) { return value.trim(); } }",
        ),
        (
            "client/shared/utils/DateUtils.js",
            "class DateUtils { static year() { return 'UnusedDateMarker'; } }",
        ),
    ]);
    let alpha = UtilityReachTests::composed(
        root.path(),
        "client/services/AlphaService.js",
        "const price = PriceUtils.label(5);\n",
    );
    let beta = UtilityReachTests::composed(
        root.path(),
        "client/services/BetaService.js",
        "// PriceUtils and DateUtils are only named in this comment\nconst text = 'DateUtils';\n",
    );
    assert!(alpha.contains("class PriceUtils"), "{alpha}");
    assert!(alpha.contains("class TextUtils"), "{alpha}");
    assert!(!alpha.contains("UnusedDateMarker"), "{alpha}");
    assert!(!beta.contains("class PriceUtils"), "{beta}");
    assert!(!beta.contains("class TextUtils"), "{beta}");
    assert!(!beta.contains("UnusedDateMarker"), "{beta}");
    assert!(beta.len() < alpha.len());
}

#[test]
fn a_dart_service_holds_only_the_utilities_it_names() {
    let root = UtilityReachTests::project(&[
        (
            "client/shared/utils/PriceUtils.dart",
            "class PriceUtils {\n  static String label(int cents) => TextUtils.trim('\\$' + cents.toString());\n}\n",
        ),
        (
            "client/shared/utils/TextUtils.dart",
            "class TextUtils {\n  static String trim(String value) => value.trim();\n}\n",
        ),
        (
            "client/shared/utils/DateUtils.dart",
            "class DateUtils {\n  static String year() => 'UnusedDateMarker';\n}\n",
        ),
    ]);
    let alpha = UtilityReachTests::composed(
        root.path(),
        "client/services/AlphaService.dart",
        "@Service\nclass AlphaService {\n  String price() => PriceUtils.label(5);\n}\n",
    );
    let beta = UtilityReachTests::composed(
        root.path(),
        "client/services/BetaService.dart",
        "@Service\nclass BetaService {\n  String title() => 'Ready';\n}\n",
    );
    assert!(alpha.contains("class PriceUtils"), "{alpha}");
    assert!(alpha.contains("class TextUtils"), "{alpha}");
    assert!(!alpha.contains("UnusedDateMarker"), "{alpha}");
    assert!(!beta.contains("class PriceUtils"), "{beta}");
    assert!(!beta.contains("class TextUtils"), "{beta}");
    assert!(!beta.contains("UnusedDateMarker"), "{beta}");
}
