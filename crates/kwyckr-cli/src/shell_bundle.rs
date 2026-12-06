use crate::build_target::BuildTarget;
use crate::web_build_report::WebBuildReport;
use kwyckr::KwyckrCode;
use kwyckr::{BuildOptions, Failure, WebCompiler};
use std::path::Path;

pub struct ShellBundle;

impl ShellBundle {
    const TARGET_CODE: u16 = 1001;

    pub async fn execute(
        project: &Path,
        out_dir: &Path,
        targets: &[BuildTarget],
        no_incremental: bool,
    ) -> Result<(), Failure> {
        Self::check_targets(targets)?;
        let options = BuildOptions {
            output_directory: out_dir.to_path_buf(),
            incremental: !no_incremental,
            ..BuildOptions::default()
        };
        let result = WebCompiler::build_shell_async(project, &options).await?;
        WebBuildReport::print(project, &result)
    }

    fn check_targets(targets: &[BuildTarget]) -> Result<(), Failure> {
        if targets == [BuildTarget::Web] {
            return Ok(());
        }
        Err(dyckr_cli::CliFailure::coded(
            KwyckrCode::from_number(Self::TARGET_CODE),
            "bundle --shell-only builds the web shell only.",
            "Drop --target, or use --target web.",
        ))
    }
}
