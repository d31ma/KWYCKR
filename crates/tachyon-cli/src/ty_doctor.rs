use crate::ty_host::TyHost;
use kwyckr_cli::{DoctorArgs, ToolStep};
use std::io::Write as _;
use std::path::Path;
use tachyon_core::Failure;
use tachyon_core::doctor::DoctorReport;

pub struct TyDoctor;

impl TyDoctor {
    const NOT_READY: i32 = 1;
    const EMPTY_JSON: &'static str = "{}";

    pub fn execute(args: &DoctorArgs) -> Result<(), Failure> {
        Self::install_when_asked(args)?;
        let report = DoctorReport::check_for_release(&args.project, args.release)?;
        Self::print(&report, args.json);
        Self::exit_when_not_ready(&report);
        Ok(())
    }

    fn install_when_asked(args: &DoctorArgs) -> Result<(), Failure> {
        if !args.install.install {
            return Ok(());
        }
        Self::install(&args.project, args.install.yes)
    }

    fn install(project: &Path, yes: bool) -> Result<(), Failure> {
        ToolStep {
            host: &TyHost::HOST,
        }
        .install_for_project(project, yes)
    }

    fn print(report: &DoctorReport, json: bool) {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(report)
                    .unwrap_or_else(|_| String::from(Self::EMPTY_JSON))
            );
            return;
        }
        print!("{}", report.to_text());
    }

    fn exit_when_not_ready(report: &DoctorReport) {
        if report.is_ready() {
            return;
        }
        let _ = std::io::stdout().flush();
        std::process::exit(Self::NOT_READY);
    }
}
