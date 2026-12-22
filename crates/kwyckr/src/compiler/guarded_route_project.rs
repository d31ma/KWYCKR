#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;

pub(crate) struct GuardedRouteProject;

impl GuardedRouteProject {
    const ORDERS_PAGE: &'static str = "client/pages/orders/view.html";
    const PAGE_TEXT: &'static str = "<test-view1 />";
    const PAGE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/test/view1/view.html";
    const VIEW_TEXT: &'static str = "<main aria-label=\"Home\"><h1>Home</h1></main>";
    const ROLES: [(&'static str, &'static str); 2] = [
        ("server/roles/Admin.js", "export default class Admin {}\n"),
        ("server/roles/Editor.js", "export default class Editor {}\n"),
    ];
    const USER_PROVIDER: (&'static str, &'static str) = (
        "server/controllers/AppIdentityProvider.js",
        "@IdentityProvider\nexport class AppIdentityProvider {\n  identify(@FromHeader(\"x-test-user\") user, @FromHeader(\"x-test-roles\") roles) {\n    return { user, roles: roles.split(\",\") };\n  }\n}\n",
    );
    const ORDERS: (&'static str, &'static str) = (
        "server/controllers/OrdersController.js",
        "@RequestRoute(\"/orders\")\n@Allow(Admin)\nexport class OrdersController {\n  @GetRoute\n  getOrders() {\n    return { list: \"admins\" };\n  }\n}\n",
    );
    const LEDGER: [(&'static str, &'static str); 3] = [
        (
            "server/controllers/LedgerController.js",
            "@RequestRoute(\"/ledger\")\n@Allow(Admin)\nexport class LedgerController {\n  /** @returns {Summary} */\n  @GetRoute\n  @Public\n  getSummary() {\n    return { total: 1 };\n  }\n\n  /** @param {Secret} secret */\n  @PostRoute\n  postRecord(@FromBody secret) {\n    return { saved: true };\n  }\n}\n",
        ),
        (
            "server/models/Summary.js",
            "/**\n * @typedef {Object} Summary\n * @property {number} total\n */\nexport {}\n",
        ),
        (
            "server/models/Secret.js",
            "/**\n * @typedef {Object} Secret\n * @property {string} vault\n */\nexport {}\n",
        ),
    ];

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, source).expect("source");
    }

    pub(crate) fn orders() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write_orders(root.path());
        root
    }

    pub(crate) fn ledger() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write_orders(root.path());
        Self::write_all(root.path(), &Self::LEDGER);
        root
    }

    pub(crate) fn orders_with_page() -> tempfile::TempDir {
        let root = Self::orders();
        Self::write(root.path(), Self::ORDERS_PAGE, Self::PAGE_TEXT);
        root
    }

    fn write_orders(root: &Path) {
        Self::write(root, Self::PAGE, Self::PAGE_TEXT);
        Self::write(root, Self::VIEW, Self::VIEW_TEXT);
        Self::write_all(root, &Self::ROLES);
        Self::write_all(root, &[Self::USER_PROVIDER, Self::ORDERS]);
    }

    fn write_all(root: &Path, files: &[(&str, &str)]) {
        for (relative, source) in files {
            Self::write(root, relative, source);
        }
    }
}
