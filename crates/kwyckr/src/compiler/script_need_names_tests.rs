use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct ScriptNeedNamesProject;

impl ScriptNeedNamesProject {
    const PAGE: [(&'static str, &'static str); 3] = [
        ("client/pages/view.html", "<basket-panel />"),
        (
            "client/components/basket/panel/view.html",
            "<p>{basket.total()} {price.one()}</p>",
        ),
        (
            "client/services/PriceService.js",
            "@Service\nexport default class PriceService {\n  one() {\n    return 1\n  }\n}\n",
        ),
    ];

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("source directory: {failure}"));
        std::fs::write(path, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    async fn built(extension: &str, field: &str) -> Result<(), String> {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        for (relative, source) in Self::PAGE {
            Self::write(root.path(), relative, source);
        }
        let service = format!(
            "@Service\nexport default class BasketService {{\n  {field}\n\n  total() {{\n    return 2\n  }}\n}}\n"
        );
        let path = format!("client/services/BasketService.{extension}");
        Self::write(root.path(), &path, &service);
        WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .map(|_| ())
            .map_err(|failure| failure.to_string())
    }

    async fn refusal(extension: &str, field: &str) -> String {
        Self::built(extension, field)
            .await
            .err()
            .unwrap_or_else(|| panic!("{field} must not build"))
    }
}

#[tokio::test]
async fn a_javascript_needs_field_with_the_class_name_of_a_service_is_refused() {
    let error = ScriptNeedNamesProject::refusal("js", "@Needs\n  priceService").await;
    assert!(error.contains("KW2015"), "{error}");
    assert!(
        error.contains("'priceService' names no client service"),
        "{error}"
    );
    assert!(error.contains("PriceService is 'price'"), "{error}");
    assert!(error.contains("BasketService.js:57..69"), "{error}");
}

#[tokio::test]
async fn a_typescript_needs_field_typed_as_a_service_needs_the_name_of_that_service() {
    let error = ScriptNeedNamesProject::refusal("ts", "@Needs\n  costs!: PriceService").await;
    assert!(error.contains("'costs' names no client service"), "{error}");
    assert!(error.contains("PriceService is 'price'"), "{error}");
}

#[tokio::test]
async fn a_needs_field_with_the_name_of_the_service_builds() {
    let built = ScriptNeedNamesProject::built("js", "@Needs\n  price").await;
    assert_eq!(built, Ok(()));
}

#[tokio::test]
async fn a_field_without_the_marker_keeps_its_name() {
    let built = ScriptNeedNamesProject::built("js", "priceService").await;
    assert_eq!(built, Ok(()));
}
