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
        let path = format!("client/services/BasketService.{extension}");
        let service = Self::basket("@Service", field);
        Self::page_with(&[(&path, &service)]).await.map(|_| ())
    }

    fn basket(markers: &str, field: &str) -> String {
        format!(
            "{markers}\nexport default class BasketService {{\n  {field}\n\n  total() {{\n    return 2\n  }}\n}}\n"
        )
    }

    fn delegate(field: &str) -> String {
        format!(
            "@Delegate\nexport default class TaxDelegate {{\n  @Needs\n  {field}\n\n  tax() {{\n    return this.{field}.one()\n  }}\n}}\n"
        )
    }

    async fn delegate_page(field: &str) -> Result<String, String> {
        let delegate = Self::delegate(field);
        let service = Self::basket("@Service", "@Needs\n  taxDelegate")
            .replace("return 2", "return this.taxDelegate.tax()");
        Self::page_with(&[
            (
                "client/components/basket/panel/view.html",
                "<p>{basket.total()}</p>",
            ),
            ("client/delegates/TaxDelegate.js", &delegate),
            ("client/services/BasketService.js", &service),
        ])
        .await
    }

    async fn page_with(files: &[(&str, &str)]) -> Result<String, String> {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        for (relative, source) in Self::PAGE.iter().chain(files) {
            Self::write(root.path(), relative, source);
        }
        let result = WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .map_err(|failure| failure.to_string())?;
        std::fs::read_to_string(result.output_directory().join("index.html"))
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

#[tokio::test]
async fn a_prototype_needs_field_with_the_class_name_of_a_service_is_refused() {
    let service = ScriptNeedNamesProject::basket(
        "@Service\n@Lifetime({\"value\":\"prototype\"})",
        "@Needs\n  priceService",
    );
    let error =
        ScriptNeedNamesProject::page_with(&[("client/services/BasketService.js", &service)])
            .await
            .err()
            .unwrap_or_else(|| panic!("the field must not build"));
    assert!(error.contains("KW2015"), "{error}");
    assert!(error.contains("PriceService is 'price'"), "{error}");
}

#[tokio::test]
async fn a_delegate_needs_field_with_the_class_name_of_a_service_is_refused() {
    let error = ScriptNeedNamesProject::delegate_page("priceService")
        .await
        .err()
        .unwrap_or_else(|| panic!("the field must not build"));
    assert!(error.contains("KW2015"), "{error}");
    assert!(error.contains("PriceService is 'price'"), "{error}");
    assert!(error.contains("client/delegates/TaxDelegate.js"), "{error}");
}

#[tokio::test]
async fn a_page_loads_a_service_that_only_a_delegate_needs() {
    let page = ScriptNeedNamesProject::delegate_page("price")
        .await
        .unwrap_or_else(|failure| panic!("the page builds: {failure}"));
    assert!(page.contains("services/PriceService.js"), "{page}");
}

#[tokio::test]
async fn a_needs_field_whose_named_is_a_service_is_refused() {
    let field = "@Needs\n  @Named(\"PriceService\")\n  costs";
    let error = ScriptNeedNamesProject::refusal("js", field).await;
    assert!(error.contains("'costs' names no client service"), "{error}");
    assert!(error.contains("PriceService is 'price'"), "{error}");
}

#[tokio::test]
async fn a_typescript_delegate_needs_the_name_of_the_service() {
    let delegate = ScriptNeedNamesProject::delegate("priceService")
        .replace("priceService\n", "priceService!: PriceService\n")
        .replace("tax()", "tax(): number");
    let service = ScriptNeedNamesProject::basket("@Service", "@Needs\n  taxDelegate!: TaxDelegate")
        .replace("total()", "total(): number")
        .replace("return 2", "return this.taxDelegate.tax()");
    let error = ScriptNeedNamesProject::page_with(&[
        ("client/delegates/TaxDelegate.ts", &delegate),
        ("client/services/BasketService.ts", &service),
    ])
    .await
    .err()
    .unwrap_or_else(|| panic!("the field must not build"));
    assert!(error.contains("client/delegates/TaxDelegate.ts"), "{error}");
    assert!(error.contains("PriceService is 'price'"), "{error}");
}
