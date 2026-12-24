use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct UnfilledNeedsProject;

impl UnfilledNeedsProject {
    const PROTOTYPE: &'static str = "@Service\n@Lifetime({\"value\":\"prototype\"})";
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

    fn basket(markers: &str, field: &str) -> String {
        format!(
            "{markers}\nexport default class BasketService {{\n  {field}\n\n  total() {{\n    return 2\n  }}\n}}\n"
        )
    }

    async fn built(files: &[(&str, &str)]) -> Result<(), String> {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        for (relative, source) in Self::PAGE.iter().chain(files) {
            Self::write(root.path(), relative, source);
        }
        WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .map(|_| ())
            .map_err(|failure| failure.to_string())
    }

    async fn refusal(files: &[(&str, &str)]) -> String {
        Self::built(files)
            .await
            .err()
            .unwrap_or_else(|| panic!("the unknown name must not build"))
    }
}

#[tokio::test]
async fn a_javascript_needs_name_that_matches_nothing_is_refused_with_the_names_that_exist() {
    let service = UnfilledNeedsProject::basket("@Service", "@Needs\n  nothing");
    let error =
        UnfilledNeedsProject::refusal(&[("client/services/BasketService.js", &service)]).await;
    assert!(error.contains("KW2015"), "{error}");
    assert!(
        error.contains("The @Needs field 'nothing' of BasketService"),
        "{error}"
    );
    assert!(error.contains("basket, price"), "{error}");
    assert!(error.contains("lifecycle"), "{error}");
    assert!(error.contains("BasketService.js:57..64"), "{error}");
}

#[tokio::test]
async fn a_typescript_needs_name_that_matches_nothing_is_refused() {
    let service = UnfilledNeedsProject::basket("@Service", "@Needs\n  nothing!: Missing")
        .replace("total()", "total(): number");
    let error =
        UnfilledNeedsProject::refusal(&[("client/services/BasketService.ts", &service)]).await;
    assert!(error.contains("KW2015"), "{error}");
    assert!(error.contains("'nothing' of BasketService"), "{error}");
}

#[tokio::test]
async fn a_delegate_needs_name_that_matches_nothing_is_refused() {
    let delegate = "@Delegate\nexport default class TaxDelegate {\n  @Needs\n  nothing\n\n  tax() {\n    return 1\n  }\n}\n";
    let service = UnfilledNeedsProject::basket("@Service", "@Needs\n  taxDelegate")
        .replace("return 2", "return this.taxDelegate.tax()");
    let error = UnfilledNeedsProject::refusal(&[
        ("client/delegates/TaxDelegate.js", delegate),
        ("client/services/BasketService.js", &service),
    ])
    .await;
    assert!(error.contains("'nothing' of TaxDelegate"), "{error}");
    assert!(error.contains("taxDelegate"), "{error}");
}

#[tokio::test]
async fn a_service_for_each_component_with_an_unknown_name_is_refused() {
    let service =
        UnfilledNeedsProject::basket(UnfilledNeedsProject::PROTOTYPE, "@Needs\n  nothing");
    let error =
        UnfilledNeedsProject::refusal(&[("client/services/BasketService.js", &service)]).await;
    assert!(error.contains("'nothing' of BasketService"), "{error}");
}

#[tokio::test]
async fn a_property_that_the_page_passes_fills_a_service_for_each_component() {
    let service = UnfilledNeedsProject::basket(UnfilledNeedsProject::PROTOTYPE, "@Needs\n  region");
    let built = UnfilledNeedsProject::built(&[
        (
            "client/pages/view.html",
            "<basket-panel region=\"north\" />",
        ),
        ("client/services/BasketService.js", &service),
    ])
    .await;
    assert_eq!(built, Ok(()));
}

#[tokio::test]
async fn a_property_that_the_page_passes_never_reaches_a_shared_service() {
    let service = UnfilledNeedsProject::basket("@Service", "@Needs\n  region");
    let error = UnfilledNeedsProject::refusal(&[
        (
            "client/pages/view.html",
            "<basket-panel region=\"north\" />",
        ),
        ("client/services/BasketService.js", &service),
    ])
    .await;
    assert!(error.contains("'region' of BasketService"), "{error}");
}

#[tokio::test]
async fn names_that_the_page_fills_build() {
    let service = UnfilledNeedsProject::basket(
        "@Service",
        "@Needs\n  lifecycle\n\n  @Needs\n  applicationEventPublisher\n\n  @Needs\n  price",
    );
    let built =
        UnfilledNeedsProject::built(&[("client/services/BasketService.js", &service)]).await;
    assert_eq!(built, Ok(()));
}

#[tokio::test]
async fn a_typescript_field_typed_as_a_delegate_keeps_its_own_name() {
    let delegate =
        "@Delegate\nexport default class TaxDelegate {\n  tax(): number {\n    return 1\n  }\n}\n";
    let service = UnfilledNeedsProject::basket("@Service", "@Needs\n  amounts!: TaxDelegate")
        .replace("total()", "total(): number")
        .replace("return 2", "return this.amounts.tax()");
    let built = UnfilledNeedsProject::built(&[
        ("client/delegates/TaxDelegate.ts", delegate),
        ("client/services/BasketService.ts", &service),
    ])
    .await;
    assert_eq!(built, Ok(()));
}
