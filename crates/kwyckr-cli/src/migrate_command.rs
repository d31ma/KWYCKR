use clap::Subcommand;
use kwyckr::Failure;
use kwyckr_migrate::{MigrationAnalysis, MigrationFix};
use std::io::Write as _;
use std::path::{Path, PathBuf};

#[derive(Debug, Subcommand)]
pub enum MigrateCommand {
    #[command(about = "Report every construct that this implementation does not yet support")]
    Check {
        #[arg(help = "Project root", default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Emit the machine-readable report instead of the human summary",
            long
        )]
        json: bool,
        #[arg(
            help = "Exit successfully even when unsupported constructs are found",
            long
        )]
        allow_unsupported: bool,
    },
    #[command(
        about = "Print the automatic fixes for the breaking changes of yckr --kw and the manual steps",
        long_about = "Print the automatic fixes for the breaking changes of yckr --kw and the manual steps.\n\nThe fixes delete imports from 'tachyon:behaviors' (ADR 0046) and turn an old root middleware class Handler, whose HTTP method functions all hold the same code, into class Middleware with before(request) and after(request) (ADR 0044). They rename old annotations to their plain English names in every language, move files from the renamed role folders repositories/, configurations/ and mappers/ to stores/, setups/ and converters/, and rename the moved role types and test setups everywhere they are named (ADR 0047). They rename a class file after its one class, or the class after its file when other files use the file name, and split a models file with several models into one file per model, next to the old file (ADR 0067). Files that break the one-class rule, and imports, middleware or moves that cannot be changed safely, are listed as manual steps. Nothing is written without --write. Files are only moved inside client/ and server/, never deleted, and symbolic links are never followed."
    )]
    Fix {
        #[arg(help = "Project root", default_value = ".")]
        project: PathBuf,
        #[arg(help = "Write the printed changes to the project files", long)]
        write: bool,
    },
}

impl MigrateCommand {
    #[must_use]
    pub fn project(&self) -> &Path {
        match self {
            Self::Check { project, .. } | Self::Fix { project, .. } => project,
        }
    }

    pub fn execute(&self) -> Result<(), Failure> {
        match self {
            Self::Check {
                project,
                json,
                allow_unsupported,
            } => Self::check(project, *json, *allow_unsupported),
            Self::Fix { project, write } => Self::fix(project, *write),
        }
    }

    fn fix(project: &Path, write: bool) -> Result<(), Failure> {
        let plan = MigrationFix::plan(project)?;
        if write {
            plan.write(project)?;
        }
        print!("{}", plan.to_text(write));
        Ok(())
    }

    fn check(project: &Path, json: bool, allow_unsupported: bool) -> Result<(), Failure> {
        let report = MigrationAnalysis::check(project)?;
        if json {
            let stdout = std::io::stdout();
            let mut lock = stdout.lock();
            if serde_json::to_writer_pretty(&mut lock, &report).is_ok() {
                let _newline_result = writeln!(lock);
            }
        } else {
            print!("{}", report.to_text());
        }
        if allow_unsupported {
            return Ok(());
        }
        report.unsupported_failure().map_or(Ok(()), Err)
    }
}
