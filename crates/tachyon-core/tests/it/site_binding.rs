#![allow(clippy::expect_used)]

use crate::support::split_dev::SplitDev;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, TcpListener as StandardTcpListener};
use std::path::Path;
use tachyon_core::DevServerOptions;

fn write_page_project(root: &Path) {
    for (relative, contents) in [
        ("client/pages/tac.html", "<page-view />"),
        ("client/components/page/view/tac.html", "<main>Page</main>"),
    ] {
        let source = root.join(relative);
        fs::create_dir_all(source.parent().expect("parent")).expect("directory");
        fs::write(source, contents).expect("source");
    }
}

#[tokio::test]
async fn ephemeral_loopback_binding_reports_the_real_address() {
    let root = tempfile::tempdir().expect("project");
    write_page_project(root.path());
    let options = DevServerOptions {
        port: 0,
        watch: false,
        ..DevServerOptions::default()
    };
    let server = SplitDev::bind(root.path(), &options).await.expect("server");
    assert!(server.address().ip().is_loopback());
    assert_ne!(server.address().port(), 0);
    let build = server.build().expect("initial build evidence");
    assert_eq!(build.route_count(), 1);
    server.run_until(async {}).await.expect("clean shutdown");
}

#[tokio::test]
async fn unsafe_and_occupied_bindings_have_stable_diagnostics() {
    let root = tempfile::tempdir().expect("project");
    let unsafe_options = DevServerOptions {
        host: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        ..DevServerOptions::default()
    };
    let unsafe_failure = SplitDev::bind(root.path(), &unsafe_options)
        .await
        .expect_err("unsafe bind");
    assert!(unsafe_failure.to_string().contains("YC1301"));

    write_page_project(root.path());
    let occupied = StandardTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listener");
    let options = DevServerOptions {
        port: occupied.local_addr().expect("address").port(),
        watch: false,
        ..DevServerOptions::default()
    };
    let occupied_failure = SplitDev::bind(root.path(), &options)
        .await
        .expect_err("occupied");
    assert!(occupied_failure.to_string().contains("YC1302"));
}
