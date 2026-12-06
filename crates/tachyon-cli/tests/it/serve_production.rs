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
    const REFUSAL: &'static str = "KY2113";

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
    const BACKEND_WORDS: &'static str = "serve --backend";

    #[cfg(unix)]
    fn backend_command(running: &RunningTy) -> String {
        let backends = Self::backend_children(running.0.id());
        assert_eq!(
            backends.len(),
            1,
            "one backend child of ty expected: {backends:?}"
        );
        backends
            .into_iter()
            .next()
            .expect("the backend child of ty serve")
    }

    #[cfg(unix)]
    fn backend_children(ty: u32) -> Vec<String> {
        Self::children_of(ty)
            .into_iter()
            .map(Self::command_of)
            .filter(|command| command.contains(Self::BACKEND_WORDS))
            .collect()
    }

    #[cfg(unix)]
    fn children_of(parent: u32) -> Vec<u32> {
        let listing = Command::new("ps")
            .args(["-A", "-o", "pid=,ppid="])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let process: u32 = fields.next()?.parse().ok()?;
                let owner: u32 = fields.next()?.parse().ok()?;
                (owner == parent).then_some(process)
            })
            .collect()
    }

    #[cfg(unix)]
    fn command_of(process: u32) -> String {
        let output = Command::new("ps")
            .args(["-ww", "-o", "command=", "-p", &process.to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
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
    let backend = ProductionServe::backend_command(&running);
    assert!(ProductionServe::has_flag(&backend), "{backend}");
}

#[cfg(unix)]
#[test]
fn a_ty_serve_without_node_env_starts_its_backend_without_the_production_flag() {
    let root = ProbeProject::bundled();
    let mut running = ProductionServe::serve(root.path(), &[(ProductionServe::NODE_ENV, None)]);
    let _port = running.ready_port();
    let backend = ProductionServe::backend_command(&running);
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
