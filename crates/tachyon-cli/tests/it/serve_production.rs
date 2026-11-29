#![allow(clippy::expect_used)]

use crate::probe_project::ProbeProject;
use crate::running_ty::RunningTy;
use std::path::Path;
use std::process::Command;

struct ProductionServe;

impl ProductionServe {
    const NODE_ENV: &'static str = "NODE_ENV";
    const PRODUCTION: &'static str = "production";
    const ENFORCEMENT: &'static str = "YON_EGRESS_ENFORCEMENT";
    const PROXY: &'static str = "proxy";
    const REFUSAL: &'static str = "TY2113";

    fn serve(root: &Path, environment: &[(&str, Option<&str>)]) -> RunningTy {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command
            .arg("serve")
            .arg(root)
            .args(["--port", "0", "--no-watch", "--no-bundle"]);
        RunningTy::spawn_with(&mut command, environment)
    }

    #[cfg(unix)]
    const FLAG: &'static str = "--production";

    #[cfg(unix)]
    fn backend_command(root: &Path) -> String {
        let listing = Command::new("ps")
            .args(["-axo", "command="])
            .output()
            .expect("ps");
        let folder = root
            .file_name()
            .expect("folder name")
            .to_string_lossy()
            .into_owned();
        String::from_utf8_lossy(&listing.stdout)
            .lines()
            .find(|line| line.contains("serve --backend") && line.contains(&folder))
            .map(str::to_owned)
            .expect("the backend child of ty serve")
    }

    #[cfg(unix)]
    fn has_flag(command: &str) -> bool {
        command.split_whitespace().any(|word| word == Self::FLAG)
    }
}

#[cfg(unix)]
#[test]
fn a_production_ty_serve_starts_its_backend_with_the_production_flag() {
    let root = ProbeProject::bundled();
    let mut running = ProductionServe::serve(
        root.path(),
        &[(ProductionServe::NODE_ENV, Some(ProductionServe::PRODUCTION))],
    );
    let _port = running.ready_port();
    let backend = ProductionServe::backend_command(root.path());
    assert!(ProductionServe::has_flag(&backend), "{backend}");
}

#[cfg(unix)]
#[test]
fn a_ty_serve_without_node_env_starts_its_backend_without_the_production_flag() {
    let root = ProbeProject::bundled();
    let mut running = ProductionServe::serve(root.path(), &[(ProductionServe::NODE_ENV, None)]);
    let _port = running.ready_port();
    let backend = ProductionServe::backend_command(root.path());
    assert!(!ProductionServe::has_flag(&backend), "{backend}");
}

#[test]
#[cfg_attr(not(windows), ignore = "only Windows cannot confine handler processes")]
fn a_production_ty_serve_refuses_where_handlers_cannot_be_confined() {
    let root = ProbeProject::bundled();
    let mut running = ProductionServe::serve(
        root.path(),
        &[
            (ProductionServe::NODE_ENV, Some(ProductionServe::PRODUCTION)),
            (ProductionServe::ENFORCEMENT, None),
        ],
    );
    let refusal = running
        .port_or_refusal()
        .expect_err("ty serve with NODE_ENV=production must refuse");
    assert!(refusal.contains(ProductionServe::REFUSAL), "{refusal}");
}

#[test]
#[cfg_attr(not(windows), ignore = "only Windows cannot confine handler processes")]
fn a_production_ty_serve_starts_with_proxy_enforcement_where_handlers_cannot_be_confined() {
    let root = ProbeProject::bundled();
    let mut running = ProductionServe::serve(
        root.path(),
        &[
            (ProductionServe::NODE_ENV, Some(ProductionServe::PRODUCTION)),
            (ProductionServe::ENFORCEMENT, Some(ProductionServe::PROXY)),
        ],
    );
    let _port = running.ready_port();
}
