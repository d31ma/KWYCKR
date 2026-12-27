use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use crate::native_build_report::NativeBuildReport;
use crate::package_architectures::PackageArchitectures;
use crate::package_plan::PackagePlan;
use crate::web_build_report::WebBuildReport;
use kwyckr::{BuildOptions, Failure, NativeBuildOptions, NativeCompiler, WebCompiler};
use std::path::Path;
use yckr_contracts::NativeTarget;

pub struct TargetBuild<'a> {
    pub host: &'a CommandHost,
    pub project: &'a Path,
    pub no_incremental: bool,
    pub jobs: Option<usize>,
}

impl TargetBuild<'_> {
    pub async fn build(&self, out_dir: &Path, target: BuildTarget) -> Result<(), Failure> {
        let plan = PackagePlan {
            package: true,
            release: false,
            device: false,
            architectures: PackageArchitectures::default(),
        };
        self.with_package(out_dir, target, plan).await
    }

    pub async fn with_package(
        &self,
        out_dir: &Path,
        target: BuildTarget,
        plan: PackagePlan,
    ) -> Result<(), Failure> {
        if target == BuildTarget::All {
            self.web(&out_dir.join("web")).await?;
            for native in [
                NativeTarget::Macos,
                NativeTarget::Windows,
                NativeTarget::Linux,
                NativeTarget::Android,
                NativeTarget::Ios,
            ] {
                self.native(out_dir, native, plan).await?;
            }
            return Ok(());
        }
        if let Some(native) = target.native() {
            return self.native(out_dir, native, plan).await;
        }

        self.web(out_dir).await
    }

    async fn web(&self, out_dir: &Path) -> Result<(), Failure> {
        let project = (self.host.discovery)(self.project)?;
        let result = WebCompiler::build_project_async(
            &project,
            &BuildOptions {
                output_directory: out_dir.to_path_buf(),
                incremental: !self.no_incremental,
                jobs: self.jobs,
                ..BuildOptions::default()
            },
        )
        .await?;
        WebBuildReport::print(self.project, &result)
    }

    async fn native(
        &self,
        out_dir: &Path,
        native: NativeTarget,
        plan: PackagePlan,
    ) -> Result<(), Failure> {
        let project = (self.host.discovery)(self.project)?;
        let result = NativeCompiler::build_project_async(
            &project,
            &NativeBuildOptions {
                output_directory: out_dir.to_path_buf(),
                target: native,
                package: plan.package,
                release: plan.release,
                device: plan.device,
                windows_architecture: plan.architectures.windows,
                macos_architecture: plan.architectures.macos,
                android_architecture: plan.architectures.android,
                incremental: !self.no_incremental,
                development_origin: None,
                settings: kwyckr::NativeSettings::default(),
            },
        )
        .await?;
        NativeBuildReport::print(native, &result);
        Ok(())
    }
}
