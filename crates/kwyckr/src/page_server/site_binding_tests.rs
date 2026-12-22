#![allow(clippy::expect_used)]

use super::DevServerOptions;
use super::test_site::TestSite;
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::path::Path;

struct SiteBinding;

impl SiteBinding {
    fn write_page_project(root: &Path) {
        TestSite::write(root, "client/pages/view.html", "<page-view />");
        TestSite::write(
            root,
            "client/components/page/view/view.html",
            "<main>Page</main>",
        );
    }
}

#[tokio::test]
async fn ephemeral_loopback_binding_reports_the_real_address() {
    let root = tempfile::tempdir().expect("project");
    SiteBinding::write_page_project(root.path());
    let server = TestSite::bind(root.path(), &TestSite::options(false))
        .await
        .expect("server");
    let address = server.address();
    let routes = server
        .build()
        .expect("initial build evidence")
        .route_count();
    server.run_until(async {}).await.expect("clean shutdown");
    assert!(address.ip().is_loopback());
    assert_ne!(address.port(), 0);
    assert_eq!(routes, 1);
}

#[tokio::test]
async fn an_unsafe_binding_has_a_stable_diagnostic() {
    let root = tempfile::tempdir().expect("project");
    let options = DevServerOptions {
        host: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        ..DevServerOptions::default()
    };
    let failure = TestSite::bind(root.path(), &options)
        .await
        .map(drop)
        .expect_err("unsafe bind");
    assert!(failure.to_string().contains("YC1301"), "{failure}");
}

#[tokio::test]
async fn an_occupied_binding_has_a_stable_diagnostic() {
    let root = tempfile::tempdir().expect("project");
    SiteBinding::write_page_project(root.path());
    let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listener");
    let options = DevServerOptions {
        port: occupied.local_addr().expect("address").port(),
        watch: false,
        ..DevServerOptions::default()
    };
    let failure = TestSite::bind(root.path(), &options)
        .await
        .map(drop)
        .expect_err("occupied");
    assert!(failure.to_string().contains("YC1302"), "{failure}");
}
