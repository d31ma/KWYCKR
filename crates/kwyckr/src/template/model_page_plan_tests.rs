use super::{ClientViewRenderer, ComponentRegistry, Scope, ServiceRegistry, TemplateFrontend};
use std::collections::BTreeSet;
use std::path::Path;

struct ModelPagePlanTests;

impl ModelPagePlanTests {
    const PAGE_PATH: &'static str = "client/pages/view.html";
    const OUTPUT_PATH: &'static str = "index.html";
    const ROUTE: &'static str = "/";
    const SHOP_PAGE: &'static str = "<shop-view hydrate=\"load\" />\n";
    const SHOP_VIEW: (&'static str, &'static str) = (
        "client/components/shop/view/view.html",
        "<p>{shop.product.name} by {shop.product.maker.name}</p>\n<loop :for=\"item of shop.products\">\n  <button on:click=\"shop.choose(item)\">{item.name} from {item.maker.name}</button>\n</loop>\n<p>{shop.picked}</p>\n",
    );
    const SHOP_MOUNT: &'static str = "shop-view";
    const COMPILED_SERVICE_ENTRY: &'static str = "\"required\":[]";
    const RUST_SHOP: [(&'static str, &'static str); 3] = [
        (
            "client/models/Maker.rs",
            "#[derive(Clone, Debug)]\npub struct Maker {\n    pub name: String,\n}\n",
        ),
        (
            "client/models/Product.rs",
            "use crate::models::Maker;\n\n#[derive(Clone, Debug)]\npub struct Product {\n    pub name: String,\n    pub maker: Maker,\n}\n",
        ),
        (
            "client/services/ShopService.rs",
            "use crate::models::{Maker, Product};\n\n#[Service]\npub struct ShopService {\n    pub picked: String,\n    pub product: Product,\n    pub products: Vec<Product>,\n}\n\nimpl ShopService {\n    pub fn new() -> Self {\n        let product = Product { name: String::from(\"Anvil\"), maker: Maker { name: String::from(\"Acme\") } };\n        Self { picked: String::new(), products: vec![product.clone()], product }\n    }\n\n    pub fn choose(&mut self, product: Product) {\n        self.picked = product.maker.name;\n    }\n}\n",
        ),
    ];
    const CSHARP_SHOP: [(&'static str, &'static str); 3] = [
        (
            "client/models/Maker.cs",
            "public record Maker(string Name);\n",
        ),
        (
            "client/models/Product.cs",
            "public record Product(string Name, Maker Maker);\n",
        ),
        (
            "client/services/ShopService.cs",
            "using Models;\n\n[Service]\npublic class ShopService\n{\n    public string Picked = \"\";\n    public Product Product = new Product(\"Anvil\", new Maker(\"Acme\"));\n    public List<Product> Products = new List<Product> { new Product(\"Rope\", new Maker(\"Knots\")) };\n\n    public void Choose(Product product) => Picked = product.Maker.Name;\n}\n",
        ),
    ];
    const FSHARP_SHOP: [(&'static str, &'static str); 3] = [
        ("client/models/Maker.fs", "type Maker = { Name: string }\n"),
        (
            "client/models/Product.fs",
            "type Product = { Name: string; Maker: Maker }\n",
        ),
        (
            "client/services/ShopService.fs",
            "open Models\n\n[<Service>]\ntype ShopService() =\n    member val Picked : string = \"\" with get, set\n\n    member val Product : Product = { Name = \"Anvil\"; Maker = { Name = \"Acme\" } } with get, set\n\n    member val Products : Product list = [ { Name = \"Rope\"; Maker = { Name = \"Knots\" } } ] with get, set\n\n    member this.Choose(product: Product) : unit =\n        this.Picked <- product.Maker.Name\n",
        ),
    ];
    const SNIPPET_PAGE: &'static str =
        "<snippet-list :files=\"data.snippet.files\" :owner=\"data.snippet.owner\" />\n";
    const SNIPPET_DATA_NAME: &'static str = "snippet";
    const SNIPPET_FILES: [(&'static str, &'static str); 3] = [
        (
            "client/shared/data/snippet.json",
            "{ \"files\": [\"index.js\"], \"owner\": \"Ada\" }\n",
        ),
        (
            "client/components/snippet/list/view.html",
            "<p>{snippet.owner}</p>\n<loop :for=\"file of snippet.files\">\n  <p>{file}</p>\n</loop>\n",
        ),
        (
            "client/services/SnippetService.fs",
            "[<Service>]\n[<NeedsAll>]\ntype SnippetService(files: string list, owner: string) =\n    member this.Files : string list = files\n\n    member this.Owner : string = owner\n",
        ),
    ];
    const SNIPPET_REQUIRED: &'static str = "\"required\":[\"files\",\"owner\"]";

    fn write(root: &Path, files: &[(&str, &str)]) {
        for (relative, source) in files {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, source).expect("source");
        }
    }

    fn page_plan(files: &[(&str, &str)], page: &str, data: &[&str]) -> String {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), files);
        let services = ServiceRegistry::discover(root.path()).expect("services");
        let components = ComponentRegistry::discover(root.path()).expect("components");
        let program = TemplateFrontend::compile(page, Self::PAGE_PATH, &components.names())
            .expect("the page compiles");
        let shared_data = data
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<BTreeSet<_>>();
        ClientViewRenderer::new(&components, &services, &shared_data)
            .render(&program, Self::OUTPUT_PATH, &Scope::new(), Self::ROUTE)
            .unwrap_or_else(|failure| panic!("{failure}"))
            .html
    }

    fn shop_plan(language: &[(&str, &str); 3]) -> String {
        let files = [Self::SHOP_VIEW, language[0], language[1], language[2]];
        Self::page_plan(&files, Self::SHOP_PAGE, &[])
    }

    fn assert_shop_plan(plan: &str) {
        assert!(plan.contains(Self::SHOP_MOUNT), "{plan}");
        assert!(plan.contains(Self::COMPILED_SERVICE_ENTRY), "{plan}");
    }
}

#[test]
fn a_rust_service_with_model_fields_is_in_the_page_plan() {
    let plan = ModelPagePlanTests::shop_plan(&ModelPagePlanTests::RUST_SHOP);
    ModelPagePlanTests::assert_shop_plan(&plan);
}

#[test]
fn a_csharp_service_with_model_fields_is_in_the_page_plan() {
    let plan = ModelPagePlanTests::shop_plan(&ModelPagePlanTests::CSHARP_SHOP);
    ModelPagePlanTests::assert_shop_plan(&plan);
}

#[test]
fn an_fsharp_service_with_model_fields_is_in_the_page_plan() {
    let plan = ModelPagePlanTests::shop_plan(&ModelPagePlanTests::FSHARP_SHOP);
    ModelPagePlanTests::assert_shop_plan(&plan);
}

#[test]
fn an_fsharp_needs_all_service_lists_its_constructor_props_as_required_in_the_page_plan() {
    let plan = ModelPagePlanTests::page_plan(
        &ModelPagePlanTests::SNIPPET_FILES,
        ModelPagePlanTests::SNIPPET_PAGE,
        &[ModelPagePlanTests::SNIPPET_DATA_NAME],
    );
    assert!(
        plan.contains(ModelPagePlanTests::SNIPPET_REQUIRED),
        "{plan}"
    );
}
