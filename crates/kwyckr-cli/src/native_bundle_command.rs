use crate::architecture_choice::ArchitectureChoice;
use crate::bundle_command::BundleCommand;
use crate::command_host::CommandHost;
use crate::native_bundle_args::NativeBundleArgs;
use crate::package_plan::PackagePlan;
use crate::render_mode::RenderMode;
use crate::target_build::TargetBuild;
use crate::target_list::TargetList;
use kwyckr::Failure;
use std::path::PathBuf;

pub struct NativeBundleCommand;

impl NativeBundleCommand {
    pub async fn execute(args: &NativeBundleArgs, host: &CommandHost) -> Result<(), Failure> {
        RenderMode::reject(args.render_mode.as_deref())?;
        let targets = TargetList::resolve(&args.target, None)?;
        let target = TargetList::require_one_native(&targets, "native-bundle", host)?;
        let architectures = ArchitectureChoice::for_targets(args.arch, &targets)?;
        BundleCommand::print_architecture_notes(args.arch, &targets)?;
        let output = args
            .out_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("dist"));
        let plan = PackagePlan {
            package: false,
            release: false,
            device: false,
            architectures,
        };
        let build = TargetBuild {
            host,
            project: &args.project,
            no_incremental: args.no_incremental,
            jobs: None,
        };
        build.with_package(&output, target, plan).await
    }
}
