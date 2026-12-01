use crate::command_exit::CommandExit;
use crate::ty_command::TyCommand;
use crate::ty_doctor::TyDoctor;
use crate::ty_help::TyHelp;
use crate::ty_host::TyHost;
use crate::ty_test::TyTest;
use clap::{CommandFactory, Parser};
use dyckr_cli::{CacheCommand, CommandWords, DiagnosticFormat};
use kwyckr_cli::{
    AddCommand, BuildCommand, BundleCommand, InitCommand, NativeBundleCommand, TypesCommand,
};
use tachyon_core::Failure;

#[derive(Debug, Parser)]
#[command(
    name = "ty",
    version = tachyon_contracts::PRODUCT_VERSION,
    about = "Tachyon CLI",
    disable_version_flag = true,
    disable_help_subcommand = true,
    help_template = "ty {version} — Tachyon CLI\n\nUsage: ty <command> [options]\n\nCommands:\n  init [name]        Create a new Tachyon app (asks questions in a terminal)\n  add                Add a language, a target or an example to an app\n  preview            Development server: Tac, Yon, or both\n  start              Serve a built bundle with Yon in production\n  bundle             Build client + native artifacts\n  bundle --native    Stage the native host without packaging\n  serve              Compatibility development-server command\n  cache [status|clean] Inspect or clear standalone runtime cache\n  test               Run the project's Test units\n  types              Write TypeScript globals for composed classes\n  doctor             Check this machine's toolchains for a project\n  api freeze         Save the API baseline that later builds compare against\n  migrate [check|fix] Find and fix what a project must change for this release\n\nRun 'ty <command> --help' for command-specific options.\n"
)]
pub struct TyCommandLine {
    #[arg(short = 'v', long = "version", global = true)]
    version: bool,
    #[arg(short = 'V', global = true, hide = true)]
    version_upper: bool,
    #[arg(long, global = true, value_enum, default_value_t = DiagnosticFormat::Human)]
    diagnostic_format: DiagnosticFormat,

    #[command(subcommand)]
    command: Option<TyCommand>,
}

impl TyCommandLine {
    const NO_COMMAND: i32 = 1;
    const FAILED: i32 = 1;

    pub async fn run() {
        tachyon_core::EgressLaunch::run_if_requested();
        let cli = Self::parse();
        Box::pin(cli.chosen()).await;
    }

    async fn chosen(&self) {
        if self.asked_for_version() {
            println!("{}", tachyon_contracts::PRODUCT_VERSION);
            return;
        }
        Box::pin(self.run_command()).await;
    }

    async fn run_command(&self) {
        let command = self.command_or_help();
        let result = Box::pin(Self::execute(command)).await;
        self.finish(result);
    }

    fn asked_for_version(&self) -> bool {
        [self.version, self.version_upper].contains(&true)
    }

    fn command_or_help(&self) -> &TyCommand {
        let Some(command) = &self.command else {
            Self::no_command();
        };
        command
    }

    fn no_command() -> ! {
        let mut root = Self::command();
        let _ = root.print_help();
        println!();
        std::process::exit(Self::NO_COMMAND);
    }

    fn finish(&self, result: Result<(), Failure>) {
        result.unwrap_or_else(|failure| self.fail(&failure));
    }

    fn fail(&self, failure: &Failure) -> ! {
        self.diagnostic_format.print_failure(failure);
        std::process::exit(Self::FAILED);
    }

    async fn execute(command: &TyCommand) -> Result<(), Failure> {
        match command {
            TyCommand::Init(args) => InitCommand::run(
                &args.target,
                args.name.as_deref(),
                &args.choices,
                &TyHost::HOST,
            ),
            TyCommand::Add { what } => AddCommand::run(what, &TyHost::HOST),
            TyCommand::Bundle(args) => BundleCommand::execute(args, &TyHost::HOST).await,
            TyCommand::Build(args) => BuildCommand::execute(args, &TyHost::HOST).await,
            TyCommand::NativeBundle(args) => {
                NativeBundleCommand::execute(args, &TyHost::HOST).await
            }
            TyCommand::Dev(args) => args.execute().await.map(CommandExit::apply),
            TyCommand::Start(args) => args.execute().await,
            TyCommand::Preview(args) => Box::pin(args.execute()).await,
            TyCommand::Doctor(args) => TyDoctor::execute(args),
            TyCommand::Cache { command } => CacheCommand::run(command.as_ref()),
            TyCommand::Test { project, coverage } => TyTest::execute(project, *coverage).await,
            TyCommand::Types { project } => TypesCommand::execute(project),
            TyCommand::Api { command } => command.execute(),
            TyCommand::Handler { command } => command.execute(CommandWords::TY).await,
            TyCommand::Migrate { command } => command.execute(),
            TyCommand::Help { command } => {
                TyHelp::print(Self::command(), command.as_deref());
                Ok(())
            }
        }
    }
}
