use dyckr_cli::utils::ProductOutput;
use kwyckr::NativeBuildResult;
use tachyon_contracts::NativeTarget;

pub struct NativeBuildReport;

impl NativeBuildReport {
    pub fn print(native: NativeTarget, result: &NativeBuildResult) {
        ProductOutput::line(&format!(
            "Built {} app hosting {} routes to {} ({}) compiled={} reused={}",
            dyckr::native_companion::native_target_directory(native),
            result.route_count(),
            result.application_bundle().display(),
            result.sha256(),
            result.compiled_routes(),
            result.reused_routes()
        ));
        result
            .notes()
            .iter()
            .for_each(|note| ProductOutput::line(note));
    }
}
