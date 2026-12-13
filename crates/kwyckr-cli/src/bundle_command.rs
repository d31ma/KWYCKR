use crate::architecture_choice::ArchitectureChoice;
use crate::build_target::BuildTarget;
use crate::bundle_args::BundleArgs;
use crate::bundle_execution::BundleExecution;
use crate::command_host::CommandHost;
use crate::device_choice::DeviceChoice;
use crate::environment_value::EnvironmentValue;
use crate::initial_build::InitialBuild;
use crate::package_plan::PackagePlan;
use crate::release_choice::ReleaseChoice;
use crate::render_mode::RenderMode;
use crate::shell_bundle::ShellBundle;
use crate::source_fingerprint::SourceFingerprint;
use crate::target_build::TargetBuild;
use crate::target_list::TargetList;
use kwyckr::TerminalText;
use kwyckr::{AppTarget, Failure, TargetSupport};
use std::path::{Path, PathBuf};
use std::time::Duration;
use yckr_cli::shutdown::{LongRunningCommand, ShutdownSignals};
use yckr_cli::signals_announcement::SignalsAnnouncement;

pub struct BundleCommand;

impl BundleCommand {
    pub async fn execute(args: &BundleArgs, host: &CommandHost) -> Result<(), Failure> {
        RenderMode::reject(args.packaging.render_mode.as_deref())?;
        if args.explain_targets {
            let requested = TargetList::resolve(&args.build.target, &[], Some(BuildTarget::All))?;
            let chosen: Vec<AppTarget> = requested
                .iter()
                .filter_map(|requested| requested.app_target())
                .collect();
            print!("{}", TargetSupport::explain(&args.project, &chosen)?);
            return Ok(());
        }
        let targets = TargetList::resolve(
            &args.build.target,
            &["TAC_BUNDLE_TARGET", "TAC_TARGET"],
            if args.build.native {
                None
            } else {
                Some(BuildTarget::Web)
            },
        )?;
        if args.build.native {
            TargetList::require_one_native(&targets, "bundle --native", host)?;
        }
        let architectures = ArchitectureChoice::for_targets(args.release.arch, &targets)?;
        Self::print_architecture_notes(args.release.arch, &targets)?;
        let release = ReleaseChoice::for_targets(
            args.release.release,
            args.build.native || args.packaging.skip_package,
            &targets,
        )?;
        let device = DeviceChoice::for_targets(
            args.release.device,
            args.build.native || args.packaging.skip_package,
            &targets,
        )?;
        DeviceChoice::print_note(device, &targets);
        let output = Self::output(args.out_dir.as_deref(), &targets);
        if args.shell_only {
            return ShellBundle::execute(
                &args.project,
                &output,
                &targets,
                args.build.no_incremental,
            )
            .await;
        }
        let options = BundleExecution {
            host: *host,
            no_incremental: args.build.no_incremental,
            watch: args.build.watch,
            initial_build: if args.compatibility.skip_initial_build {
                InitialBuild::Skip
            } else {
                InitialBuild::Run
            },
            plan: PackagePlan {
                package: !args.packaging.skip_package && !args.build.native,
                release,
                device,
                architectures,
            },
        };
        Self::run(&args.project, &output, &targets, options).await
    }

    pub fn print_architecture_notes(
        choice: Option<ArchitectureChoice>,
        targets: &[BuildTarget],
    ) -> Result<(), Failure> {
        for note in ArchitectureChoice::notes(choice, targets)? {
            println!("{note}");
        }
        Ok(())
    }

    fn output(explicit: Option<&Path>, targets: &[BuildTarget]) -> PathBuf {
        if let Some(output) = explicit {
            return output.to_path_buf();
        }
        if let Some(output) = EnvironmentValue::path("TAC_DIST_PATH") {
            return output;
        }
        if targets == [BuildTarget::Web] {
            PathBuf::from("dist/web")
        } else {
            PathBuf::from("dist")
        }
    }

    async fn run(
        project: &Path,
        out_dir: &Path,
        targets: &[BuildTarget],
        options: BundleExecution,
    ) -> Result<(), Failure> {
        let signals = Self::watch_signals(options.watch);
        kwyckr::cache::ensure_runtime()?;
        if !options.watch || options.initial_build == InitialBuild::Run {
            Self::build_targets(project, out_dir, targets, options).await?;
        }
        let Some((shutdown, announcement)) = signals else {
            return Ok(());
        };

        announcement.announce();
        println!("Watching sources and rebuilding the bundle.");
        let mut fingerprint = SourceFingerprint::of(project);
        let shutdown = shutdown.wait();
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                () = &mut shutdown => return Ok(()),
                () = tokio::time::sleep(Duration::from_millis(400)) => {
                    let next = SourceFingerprint::of(project);
                    if next == fingerprint {
                        continue;
                    }
                    fingerprint = next;
                    if let Err(failure) = Self::build_targets(project, out_dir, targets, options).await {
                        TerminalText::error_block(&failure.to_string());
                    }
                }
            }
        }
    }

    fn watch_signals(watch: bool) -> Option<(ShutdownSignals, SignalsAnnouncement)> {
        watch.then(|| ShutdownSignals::install_unannounced(LongRunningCommand::BundleWatch))
    }

    async fn build_targets(
        project: &Path,
        out_dir: &Path,
        targets: &[BuildTarget],
        options: BundleExecution,
    ) -> Result<(), Failure> {
        let plan = options.plan;
        let multiple = targets.len() > 1;
        let build = TargetBuild {
            host: &options.host,
            project,
            no_incremental: options.no_incremental,
        };
        for target in targets {
            let output = if multiple && *target == BuildTarget::Web {
                out_dir.join(BuildTarget::Web.directory())
            } else {
                out_dir.to_path_buf()
            };
            build.with_package(&output, *target, plan).await?;
        }
        Ok(())
    }
}
