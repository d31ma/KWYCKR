#![allow(clippy::expect_used)]

use super::ComposedTypes;
use std::fs;
use std::path::Path;

struct RealmGlobals;

impl RealmGlobals {
    const CLIENT: &'static str = "client";
    const SERVER: &'static str = "server";
    const EMPTY: &'static str = "export {};\n";
    const DEFAULT_MEMBER: &'static str = "default";
    const PRICE_UTILS: &'static str = "PriceUtils";
    const CLIENT_PRICE_UTILS: &'static str = "client/shared/utils/PriceUtils.js";
    const NESTED_JAVASCRIPT_UTILS: &'static str = "client/shared/utils/prices/PriceUtils.js";
    const NESTED_TYPESCRIPT_UTILS: &'static str = "client/shared/utils/prices/PriceUtils.ts";
    const DOCUMENTED_DEFAULT_UTILS: &'static str = "export default class PriceUtils {\n  /**\n   * @param {number} cents\n   * @returns {string}\n   */\n  static label(cents) { return String(cents) }\n}\n";
    const TYPED_DEFAULT_UTILS: &'static str = "export default class PriceUtils {\n  static label(cents: number): string { return String(cents) }\n}\n";
    const TYPED_NAMED_UTILS: &'static str = "export class PriceUtils {\n  static label(cents: number): string { return String(cents) }\n}\n";

    fn write(root: &Path, name: &str, source: &str) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, source).expect("source");
    }

    fn write_all(root: &Path, files: &[(&str, &str)]) {
        for (name, source) in files {
            Self::write(root, name, source);
        }
    }

    fn generated(root: &Path, realm: &str) -> String {
        ComposedTypes::write(root).expect("composed types");
        Self::declarations(root, realm)
    }

    fn built(root: &Path, realm: &str) -> String {
        crate::WebCompiler::build(root, &crate::BuildOptions::default())
            .unwrap_or_else(|failure| panic!("{failure}"));
        Self::declarations(root, realm)
    }

    fn declarations(root: &Path, realm: &str) -> String {
        fs::read_to_string(
            root.join(".tachyon/types")
                .join(realm)
                .join("composed.d.ts"),
        )
        .expect("generated file")
    }

    fn declares(text: &str, name: &str, module: &str, member: &str) -> bool {
        let target = format!("import(\"../../../{module}\").{member}");
        let declared_type = text.contains(&format!("  type {name} = {target};\n"));
        declared_type && text.contains(&format!("  const {name}: typeof {target};\n"))
    }

    fn names(text: &str) -> Vec<&str> {
        let mut found = Vec::new();
        for line in text.lines() {
            found.extend(Self::declared_name(line));
        }
        found
    }

    fn declared_name(line: &str) -> Option<&str> {
        let rest = line.strip_prefix("  const ")?;
        Some(rest.split(':').next().unwrap_or(""))
    }

    fn other_realm(realm: &str) -> &'static str {
        if realm == Self::CLIENT {
            return Self::SERVER;
        }
        Self::CLIENT
    }

    fn assert_utility_source_declaration(realm: &str, path: &str, source: &str, member: &str) {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), path, source);
        let declared = Self::generated(root.path(), realm);
        assert!(
            Self::declares(&declared, Self::PRICE_UTILS, path, member),
            "{declared}"
        );
        assert_eq!(Self::names(&declared), [Self::PRICE_UTILS]);
        assert_eq!(
            fs::read_to_string(root.path().join(path)).expect("authored source"),
            source
        );
        let other = Self::other_realm(realm);
        assert!(!Self::generated(root.path(), other).contains(Self::PRICE_UTILS));
    }
}

#[test]
fn client_roles_become_globals_with_their_source_types() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        "client/services/TopicService.ts",
        "import type { Guide } from '/models/Guide.ts'\n\n@Service\nexport default class TopicService {\n  entry(): Guide | null { return null }\n}\n",
    );
    RealmGlobals::write(
        root.path(),
        "client/stores/CartStore.js",
        "@Store\nexport class CartStore {\n  count() { return 1 }\n}\n",
    );
    RealmGlobals::write(
        root.path(),
        "client/delegates/PricingDelegate.ts",
        "@Delegate\nexport default class PricingDelegate {}\n",
    );
    let text = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert!(
        text.starts_with("export {};\n\ndeclare global {\n"),
        "{text}"
    );
    assert!(RealmGlobals::declares(
        &text,
        "TopicService",
        "client/services/TopicService.ts",
        RealmGlobals::DEFAULT_MEMBER
    ));
    assert!(RealmGlobals::declares(
        &text,
        "CartStore",
        "client/stores/CartStore.js",
        "CartStore"
    ));
    assert!(RealmGlobals::declares(
        &text,
        "PricingDelegate",
        "client/delegates/PricingDelegate.ts",
        RealmGlobals::DEFAULT_MEMBER
    ));
    assert_eq!(
        RealmGlobals::names(&text),
        ["CartStore", "PricingDelegate", "TopicService"]
    );
}

#[test]
fn only_exported_annotated_role_classes_are_declared() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write_all(
        root.path(),
        &[
            (
                "client/services/ScriptService.js",
                "@Service\nclass ScriptService {}\n",
            ),
            (
                "client/services/Delegate.js",
                "export default class Delegate {}\n",
            ),
            (
                "client/services/notes.md",
                "export default class Notes {}\n",
            ),
            (
                "client/services/CheckService.py",
                "@Service\nclass CheckService: pass\n",
            ),
            ("client/models/Guide.ts", "export class Guide {}\n"),
            (
                "client/tests/ShellServiceTest.js",
                "@Test(ShellTestSetup)\nexport default class ShellServiceTest {}\n",
            ),
            (
                "client/components/app/view.js",
                "export default class Shell {}\n",
            ),
            ("client/services/nested/view.html", "<p>entry</p>\n"),
            (
                "client/services/nested/HiddenService.js",
                "@Service\nexport default class HiddenService {}\n",
            ),
            (
                "client/services/RealService.js",
                "@Service\nexport default class RealService {}\n",
            ),
        ],
    );
    let text = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert_eq!(RealmGlobals::names(&text), ["RealService"], "{text}");
}

#[test]
fn server_globals_include_errors_error_handlers_and_route_controllers_for_test_units() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write_all(
        root.path(),
        &[
            (
                "server/services/OrdersService.js",
                "@Service\nexport default class OrdersService {}\n",
            ),
            (
                "server/controllers/OrdersController.js",
                "@RequestRoute(\"/orders\")\n@Public\nexport class OrdersController {\n  @GetRoute\n  get() {}\n}\n",
            ),
            (
                "server/controllers/OrdersErrorHandler.js",
                "@ErrorHandler\nexport class OrdersErrorHandler {}\n",
            ),
            (
                "server/errors/OrderNotFound.js",
                "export class OrderNotFound extends Error {}\n",
            ),
        ],
    );
    let text = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert_eq!(
        RealmGlobals::names(&text),
        [
            "OrderNotFound",
            "OrdersController",
            "OrdersErrorHandler",
            "OrdersService"
        ],
        "{text}"
    );
    assert!(RealmGlobals::declares(
        &text,
        "OrderNotFound",
        "server/errors/OrderNotFound.js",
        "OrderNotFound"
    ));
}

#[test]
fn client_and_server_realms_are_kept_apart() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        "client/entities/ProductEntity.ts",
        "@Entity({\"adapter\":\"data\"})\nexport default class ProductEntity {\n  @Id\n  id = ''\n}\n",
    );
    RealmGlobals::write(
        root.path(),
        "server/services/PriceService.ts",
        "@Service\nexport default class PriceService {}\n",
    );
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert_eq!(RealmGlobals::names(&client), ["ProductEntity"], "{client}");
    assert_eq!(RealmGlobals::names(&server), ["PriceService"], "{server}");
    assert!(!client.contains("server/"), "{client}");
    assert!(!server.contains("client/"), "{server}");
}

#[test]
fn exported_test_setups_are_declared_in_their_realm_for_test_units() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write_all(
        root.path(),
        &[
            (
                "client/tests/SiteTestSetup.ts",
                "@TestSetup\nexport default class SiteTestSetup {\n  static configure() { return {} }\n}\n",
            ),
            (
                "client/tests/TopicServiceTest.ts",
                "@Test(SiteTestSetup)\nexport default class TopicServiceTest {}\n",
            ),
            (
                "client/tests/HiddenTestSetup.ts",
                "@TestSetup\nclass HiddenTestSetup {}\n",
            ),
            (
                "server/tests/OrdersTestSetup.js",
                "@TestSetup\nexport default class OrdersTestSetup {}\n",
            ),
        ],
    );
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert_eq!(RealmGlobals::names(&client), ["SiteTestSetup"], "{client}");
    assert!(
        RealmGlobals::declares(
            &client,
            "SiteTestSetup",
            "client/tests/SiteTestSetup.ts",
            RealmGlobals::DEFAULT_MEMBER
        ),
        "{client}"
    );
    assert_eq!(
        RealmGlobals::names(&server),
        ["OrdersTestSetup"],
        "{server}"
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_types_folder_fails_without_writing_outside() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().expect("project");
    let outside = tempfile::tempdir().expect("outside");
    fs::create_dir(root.path().join(".tachyon")).expect("output folder");
    symlink(outside.path(), root.path().join(".tachyon/types")).expect("types link");
    let failure = ComposedTypes::write(root.path()).expect_err("symlink refused");
    assert!(failure.to_string().contains("KW1410"), "{failure}");
    assert_eq!(fs::read_dir(outside.path()).expect("outside").count(), 0);
}

#[test]
fn utility_classes_are_declared_in_their_own_realm() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        RealmGlobals::CLIENT_PRICE_UTILS,
        "export default class PriceUtils {\n  static label(cents) { return String(cents) }\n}\n",
    );
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert!(RealmGlobals::declares(
        &client,
        RealmGlobals::PRICE_UTILS,
        RealmGlobals::CLIENT_PRICE_UTILS,
        RealmGlobals::DEFAULT_MEMBER
    ));
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert!(!server.contains(RealmGlobals::PRICE_UTILS), "{server}");
}

#[test]
fn helper_classes_are_declared_in_their_own_realm() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        "client/delegates/PriceDelegate.js",
        "@Delegate\nexport default class PriceDelegate {\n  /**\n   * @param {number} cents\n   * @returns {string}\n   */\n  label(cents) { return String(cents) }\n}\n",
    );
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert!(RealmGlobals::declares(
        &client,
        "PriceDelegate",
        "client/delegates/PriceDelegate.js",
        RealmGlobals::DEFAULT_MEMBER
    ));
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert!(!server.contains("PriceDelegate"), "{server}");
}

#[test]
fn a_delegate_type_takes_on_the_public_methods_of_its_base_service() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        "server/services/TaxService.ts",
        "@Service\nexport default class TaxService {\n  rate(region: string): number {\n    return 2;\n  }\n\n  total(count: number): number {\n    return count * 10;\n  }\n\n  private secret(): number {\n    return 1;\n  }\n}\n",
    );
    RealmGlobals::write(
        root.path(),
        "server/delegates/TaxDelegate.ts",
        "@Delegate\nexport default class TaxDelegate {\n  @Needs\n  taxService!: TaxService;\n\n  total(count: number, extra: number): number {\n    return this.taxService.total(count) + extra;\n  }\n}\n",
    );
    RealmGlobals::write(
        root.path(),
        "server/delegates/RoundDelegate.ts",
        "@Delegate\nexport default class RoundDelegate {\n  round(value: number): number {\n    return value;\n  }\n}\n",
    );
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    let module = "declare module \"../../../server/delegates/TaxDelegate.ts\" {\n  export default interface TaxDelegate {\n";
    let rate =
        "    rate(...args: Parameters<TaxService[\"rate\"]>): ReturnType<TaxService[\"rate\"]>;\n";
    let total = "    total(...args: Parameters<TaxService[\"total\"]>): ReturnType<TaxService[\"total\"]>;\n";
    assert!(
        server.contains(&format!("{module}{rate}{total}  }}\n}}\n")),
        "{server}"
    );
    assert!(!server.contains("secret"), "{server}");
    assert!(!server.contains("interface RoundDelegate"), "{server}");
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert!(!client.contains("TaxDelegate"), "{client}");
}

#[test]
fn utility_declarations_preserve_default_javascript_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::CLIENT,
        RealmGlobals::NESTED_JAVASCRIPT_UTILS,
        RealmGlobals::DOCUMENTED_DEFAULT_UTILS,
        RealmGlobals::DEFAULT_MEMBER,
    );
}

#[test]
fn utility_declarations_preserve_named_javascript_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::CLIENT,
        RealmGlobals::NESTED_JAVASCRIPT_UTILS,
        "export class PriceUtils {\n  /**\n   * @param {number} cents\n   * @returns {string}\n   */\n  static label(cents) { return String(cents) }\n}\n",
        RealmGlobals::PRICE_UTILS,
    );
}

#[test]
fn utility_declarations_preserve_default_typescript_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::CLIENT,
        RealmGlobals::NESTED_TYPESCRIPT_UTILS,
        RealmGlobals::TYPED_DEFAULT_UTILS,
        RealmGlobals::DEFAULT_MEMBER,
    );
}

#[test]
fn utility_declarations_preserve_named_typescript_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::CLIENT,
        RealmGlobals::NESTED_TYPESCRIPT_UTILS,
        RealmGlobals::TYPED_NAMED_UTILS,
        RealmGlobals::PRICE_UTILS,
    );
}

#[test]
fn utility_declarations_preserve_default_yon_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::SERVER,
        "server/utils/PriceUtils.js",
        RealmGlobals::DOCUMENTED_DEFAULT_UTILS,
        RealmGlobals::DEFAULT_MEMBER,
    );
}

#[test]
fn utility_declarations_preserve_named_yon_source_exports() {
    RealmGlobals::assert_utility_source_declaration(
        RealmGlobals::SERVER,
        "server/utils/PriceUtils.ts",
        RealmGlobals::TYPED_NAMED_UTILS,
        RealmGlobals::PRICE_UTILS,
    );
}

#[test]
fn utility_declarations_do_not_publish_instance_method_sources() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        RealmGlobals::CLIENT_PRICE_UTILS,
        "export default class PriceUtils {\n  label(cents) { return String(cents) }\n}\n",
    );
    assert_eq!(
        RealmGlobals::generated(root.path(), RealmGlobals::CLIENT),
        RealmGlobals::EMPTY
    );
}

#[test]
fn utility_declarations_do_not_publish_annotated_source_classes() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        RealmGlobals::CLIENT_PRICE_UTILS,
        "@Service\nexport default class PriceUtils {\n  static label(cents) { return String(cents) }\n}\n",
    );
    assert_eq!(
        RealmGlobals::generated(root.path(), RealmGlobals::CLIENT),
        RealmGlobals::EMPTY
    );
}

#[test]
fn javascript_models_become_global_types_in_their_realm() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write(
        root.path(),
        "client/models/CartTotal.js",
        "/**\n * @typedef {Object} CartTotal\n * @property {number} total\n */\nexport {}\n",
    );
    RealmGlobals::write(
        root.path(),
        "server/models/orders/Order.js",
        "/**\n * @typedef {Object} Order\n * @property {string} sku\n */\nexport {}\n",
    );
    RealmGlobals::write(
        root.path(),
        "client/models/Guide.ts",
        "export interface Guide {\n  title: string\n}\n",
    );
    let client = RealmGlobals::generated(root.path(), RealmGlobals::CLIENT);
    assert!(
        client.contains(
            "  type CartTotal = import(\"../../../client/models/CartTotal.js\").CartTotal;\n"
        ),
        "{client}"
    );
    assert!(!client.contains("const CartTotal"), "{client}");
    assert!(!client.contains("Guide"), "{client}");
    assert!(!client.contains("Order"), "{client}");
    let server = RealmGlobals::generated(root.path(), RealmGlobals::SERVER);
    assert!(
        server
            .contains("  type Order = import(\"../../../server/models/orders/Order.js\").Order;\n"),
        "{server}"
    );
}

#[test]
fn the_build_writes_the_composed_types() {
    let root = tempfile::tempdir().expect("project");
    RealmGlobals::write_all(
        root.path(),
        &[
            ("client/pages/view.html", "<home-view />\n"),
            (
                "client/components/home/view/view.html",
                "<main>Home</main>\n",
            ),
            (
                "client/services/HomeService.js",
                "@Service\nexport default class HomeService {}\n",
            ),
        ],
    );
    let text = RealmGlobals::built(root.path(), RealmGlobals::CLIENT);
    assert_eq!(RealmGlobals::names(&text), ["HomeService"]);
}
