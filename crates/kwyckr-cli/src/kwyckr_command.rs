use crate::add_what::AddWhat;
use crate::api_command::ApiCommand;
use crate::build_args::BuildArgs;
use crate::bundle_args::BundleArgs;
use crate::doctor_args::DoctorArgs;
use crate::init_args::InitArgs;
use crate::migrate_command::MigrateCommand;
use crate::native_bundle_args::NativeBundleArgs;
use crate::preview_args::PreviewArgs;
use crate::serve_args::ServeArgs;
use crate::start_args::StartArgs;
use clap::Subcommand;
use std::path::{Path, PathBuf};
use yckr_cli::{CacheCommand, CommandWords};

#[derive(Debug, Subcommand)]
pub enum KwyckrCommand {
    #[command(
        about = "Create a new KWYCKR app. In a terminal it asks questions; every answer is also an option",
        display_order = 1
    )]
    Init(Box<InitArgs>),
    #[command(
        about = "Add a language, a target or an example to an existing app",
        display_order = 2
    )]
    Add {
        #[command(subcommand)]
        what: AddWhat,
    },
    #[command(about = "Build client and native artifacts", display_order = 3)]
    Bundle(Box<BundleArgs>),
    #[command(about = "Rewrite-internal deterministic build command", hide = true)]
    Build(BuildArgs),
    #[command(about = "Generate a native host application", display_order = 4)]
    NativeBundle(NativeBundleArgs),
    #[command(
        about = "Run the development frontend; it links to a running kyckr backend and never starts one",
        name = "serve",
        alias = "dev",
        display_order = 2,
        after_help = CommandWords::TWO_COMMAND_FLOW
    )]
    Serve(Box<ServeArgs>),
    #[command(
        about = "Serve an existing bundle and link it to an explicit running backend; needs --backend and --key-file"
    )]
    Start(Box<StartArgs>),
    #[command(
        about = "Run the development frontend for a target, or preview an existing static bundle",
        display_order = 5,
        after_help = CommandWords::TWO_COMMAND_FLOW
    )]
    Preview(Box<PreviewArgs>),
    #[command(
        about = "Report whether this machine has the client toolchains a project needs",
        after_help = "Exit status:\n  0  every client toolchain the project needs to build is ready\n  1  a needed toolchain is missing or too old, or the project cannot be read\n\nThe backend's toolchains are checked by yckr --k doctor. Toolchains needed only to bundle or release a native target are reported as info and do not change the exit status. With --release, those of the targets this machine can build are needed too."
    )]
    Doctor(DoctorArgs),
    #[command(about = "Inspect or clear the installation cache", display_order = 6)]
    Cache {
        #[command(subcommand)]
        command: Option<CacheCommand>,
    },
    #[command(
        about = "Run the client `Test` units under client/tests, and write the composed types and the coverage record"
    )]
    Test {
        #[arg(help = "Project root holding client/tests", default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Fail when a public method of an annotated class no case names",
            long
        )]
        coverage: bool,
    },
    #[command(
        about = "Write TypeScript globals for the JavaScript and TypeScript classes yckr --kw composes"
    )]
    Types {
        #[arg(help = "Project root", default_value = ".")]
        project: PathBuf,
    },
    #[command(about = "Save the API baseline that later builds compare against")]
    Api {
        #[command(subcommand)]
        command: ApiCommand,
    },
    #[command(
        about = "Find what a project must change for this release, and apply the automatic fixes",
        after_help = "`yckr --kw migrate check` lists the constructs this release does not support. `yckr --kw migrate fix` prints the automatic fixes for the breaking changes and the manual steps; `yckr --kw migrate fix --write` applies the fixes."
    )]
    Migrate {
        #[command(subcommand)]
        command: MigrateCommand,
    },
}

impl KwyckrCommand {
    const WORKING_FOLDER: &'static str = ".";

    pub fn project_root(&self) -> &Path {
        match self {
            Self::Init(args) => &args.target,
            Self::Add { what } => what.project(),
            Self::Bundle(args) => &args.project,
            Self::Build(args) => &args.project,
            Self::NativeBundle(args) => &args.project,
            Self::Serve(args) => &args.project,
            Self::Start(args) => &args.project,
            Self::Preview(args) => &args.project,
            Self::Doctor(args) => &args.project,
            Self::Test { project, .. } | Self::Types { project } => project,
            Self::Api { command } => command.project(),
            Self::Migrate { command } => command.project(),
            Self::Cache { .. } => Path::new(Self::WORKING_FOLDER),
        }
    }
}
