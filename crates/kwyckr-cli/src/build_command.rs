use crate::build_args::BuildArgs;
use crate::command_host::CommandHost;
use crate::target_build::TargetBuild;
use kwyckr::TerminalText;
use kwyckr::{Failure, SimplerForms};

pub struct BuildCommand;

impl BuildCommand {
    pub async fn execute(args: &BuildArgs, host: &CommandHost) -> Result<(), Failure> {
        TerminalText::error_block(&SimplerForms::report(&args.project));
        let build = TargetBuild {
            host,
            project: &args.project,
            no_incremental: args.no_incremental,
            jobs: args.jobs.map(std::num::NonZeroUsize::get),
        };
        build.build(&args.out_dir, args.target).await
    }
}
