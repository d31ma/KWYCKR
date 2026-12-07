use crate::ty_preview_args::TyPreviewArgs;
use crate::ty_serve_args::TyServeArgs;
use crate::ty_start_args::TyStartArgs;
use clap::Subcommand;
use dyckr_cli::CacheCommand;
use kwyckr_cli::{
    AddWhat, ApiCommand, BuildArgs, BundleArgs, DoctorArgs, InitArgs, MigrateCommand,
    NativeBundleArgs,
};
use kyckr_cli::HandlerCommand;
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum TyCommand {
    #[command(
        about = "Create a new Tachyon app. In a terminal it asks questions; every answer is also an option",
        display_order = 1
    )]
    Init(InitArgs),
    #[command(
        about = "Add a language, a target or an example to an existing app",
        display_order = 2
    )]
    Add {
        #[command(subcommand)]
        what: AddWhat,
    },
    #[command(about = "Build client and native artifacts", display_order = 3)]
    Bundle(BundleArgs),
    #[command(about = "Rewrite-internal deterministic build command", hide = true)]
    Build(BuildArgs),
    #[command(about = "Generate a native host application", display_order = 4)]
    NativeBundle(NativeBundleArgs),
    #[command(
        about = "Run the Tachyon server",
        name = "serve",
        alias = "dev",
        display_order = 2
    )]
    Dev(Box<TyServeArgs>),
    #[command(about = "Serve an existing bundle and supervised Yon handlers without rebuilding")]
    Start(Box<TyStartArgs>),
    #[command(
        about = "Run the Tac/Yon development server, or preview an existing static bundle",
        display_order = 5
    )]
    Preview(Box<TyPreviewArgs>),
    #[command(
        about = "Report whether this machine has the toolchains a project needs",
        after_help = "Exit status:\n  0  every toolchain the project needs to build and serve is ready\n  1  a needed toolchain is missing or too old, or the project cannot be read\n\nToolchains needed only to bundle or release a native target are reported as info and do not change the exit status. With --release, those of the targets this machine can build are needed too."
    )]
    Doctor(DoctorArgs),
    #[command(about = "Inspect or clear the installation cache", display_order = 6)]
    Cache {
        #[command(subcommand)]
        command: Option<CacheCommand>,
    },
    #[command(about = "Run the project's `Test` units")]
    Test {
        #[arg(help = "Project root holding server/tests", default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Fail when a public method of an annotated class no case names",
            long
        )]
        coverage: bool,
    },
    #[command(
        about = "Write TypeScript globals for the JavaScript and TypeScript classes Tachyon composes"
    )]
    Types {
        #[arg(help = "Tachyon project root", default_value = ".")]
        project: PathBuf,
    },
    #[command(about = "Save the API baseline that later builds compare against")]
    Api {
        #[command(subcommand)]
        command: ApiCommand,
    },
    #[command(about = "Invoke and inspect supervised Yon handlers", hide = true)]
    Handler {
        #[command(subcommand)]
        command: HandlerCommand,
    },
    #[command(
        about = "Find what a project must change for this release, and apply the automatic fixes",
        after_help = "`ty migrate check` lists the constructs this release does not support. `ty migrate fix` prints the automatic fixes for Tachyon's breaking changes and the manual steps; `ty migrate fix --write` applies the fixes."
    )]
    Migrate {
        #[command(subcommand)]
        command: MigrateCommand,
    },
    #[command(about = "Print command help", hide = true)]
    Help {
        #[arg(help = "Optional command whose help should be printed")]
        command: Option<String>,
    },
}
