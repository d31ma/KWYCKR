use crate::command_host::CommandHost;
use crate::doctor_args::DoctorArgs;
use crate::tool_step::ToolStep;
use dyckr_cli::ToolchainReport;
use kwyckr::Failure;
use std::path::Path;

pub struct ClientDoctorCommand;

impl ClientDoctorCommand {
    pub fn execute(args: &DoctorArgs, host: &CommandHost) -> Result<(), Failure> {
        Self::install_when_asked(args, host)?;
        let root = ToolchainReport::existing_project(&args.project, host.name)?;
        let toolchains = CommandHost::client_toolchains_for(&root, args.release)?;
        ToolchainReport::new(toolchains).print(args.json);
        Ok(())
    }

    fn install_when_asked(args: &DoctorArgs, host: &CommandHost) -> Result<(), Failure> {
        if !args.install.install {
            return Ok(());
        }
        ToolStep { host }.install_for_project(Path::new(&args.project), args.install.yes)
    }
}
