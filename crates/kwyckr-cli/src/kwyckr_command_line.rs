use crate::add_command::AddCommand;
use crate::build_command::BuildCommand;
use crate::bundle_command::BundleCommand;
use crate::client_doctor_command::ClientDoctorCommand;
use crate::client_test_command::ClientTestCommand;
use crate::command_host::CommandHost;
use crate::init_command::InitCommand;
use crate::kwyckr_command::KwyckrCommand;
use crate::native_bundle_command::NativeBundleCommand;
use crate::types_command::TypesCommand;
use clap::{CommandFactory, Parser};
use dyckr_cli::{CacheCommand, DiagnosticFormat};
use kwyckr::Failure;

#[derive(Debug, Parser)]
#[command(
    name = "kwyckr",
    version = tachyon_contracts::PRODUCT_VERSION,
    about = "KWYCKR, the Tac frontend command set (run it as `yckr --kw <command>`)",
    disable_version_flag = true
)]
pub struct KwyckrCommandLine {
    #[arg(short = 'v', long = "version", global = true)]
    version: bool,
    #[arg(short = 'V', global = true, hide = true)]
    version_upper: bool,
    #[arg(long, global = true, value_enum, default_value_t = DiagnosticFormat::Human)]
    diagnostic_format: DiagnosticFormat,

    #[command(subcommand)]
    command: Option<KwyckrCommand>,
}

impl KwyckrCommandLine {
    pub async fn run() {
        let cli = Self::parse();
        if cli.version || cli.version_upper {
            println!("{}", tachyon_contracts::PRODUCT_VERSION);
            return;
        }
        let Some(command) = &cli.command else {
            let mut root = Self::command();
            let _ = root.print_help();
            println!();
            std::process::exit(1);
        };
        if let Err(failure) = Self::execute(command).await {
            cli.diagnostic_format.print_failure(&failure);
            std::process::exit(1);
        }
    }

    async fn execute(command: &KwyckrCommand) -> Result<(), Failure> {
        let host = CommandHost::KWYCKR;
        match command {
            KwyckrCommand::Init(args) => {
                InitCommand::run(&args.target, args.name.as_deref(), &args.choices, &host)
            }
            KwyckrCommand::Add { what } => AddCommand::run(what, &host),
            KwyckrCommand::Doctor(args) => ClientDoctorCommand::execute(args, &host),
            KwyckrCommand::Bundle(args) => Box::pin(BundleCommand::execute(args, &host)).await,
            KwyckrCommand::Build(args) => Box::pin(BuildCommand::execute(args, &host)).await,
            KwyckrCommand::NativeBundle(args) => {
                Box::pin(NativeBundleCommand::execute(args, &host)).await
            }
            KwyckrCommand::Serve(args) => Box::pin(args.execute()).await,
            KwyckrCommand::Start(args) => Box::pin(args.execute()).await,
            KwyckrCommand::Preview(args) => Box::pin(args.execute()).await,
            KwyckrCommand::Cache { command } => CacheCommand::run(command.as_ref()),
            KwyckrCommand::Test { project, coverage } => {
                ClientTestCommand::execute(project, *coverage)
            }
            KwyckrCommand::Types { project } => TypesCommand::execute(project),
            KwyckrCommand::Api { command } => command.execute(),
            KwyckrCommand::Migrate { command } => command.execute(),
        }
    }
}
