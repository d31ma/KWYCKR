use std::process::Command;
use yckr_core::node_driver::NodeDriver;

pub fn swift_web_ready() -> bool {
    let toolchains = crate::MachineToolchains::current().ok();
    let sdk = toolchains.and_then(crate::MachineToolchains::swift_wasm_sdk);
    let required = sdk.is_some();
    let has_sdk = sdk.is_some_and(|path| path.join("WASI.sdk").is_dir());
    let compiler = toolchains
        .and_then(crate::MachineToolchains::swift_wasm_compiler)
        .map_or_else(|| "swiftc".into(), std::ffi::OsString::from);
    let swiftc_runs = Command::new(&compiler)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ready = has_sdk && swiftc_runs && NodeDriver::available();
    assert!(
        ready || !required,
        "toolchains.swiftWasmSdk is set in application.local.json, so its WASI.sdk, {} and node must work and the Swift web test must run instead of skipping",
        compiler.to_string_lossy()
    );
    ready
}
