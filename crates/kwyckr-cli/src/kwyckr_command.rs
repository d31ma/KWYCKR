use crate::api_command::ApiCommand;
use crate::build_args::BuildArgs;
use crate::bundle_args::BundleArgs;
use crate::migrate_command::MigrateCommand;
use crate::native_bundle_args::NativeBundleArgs;
use clap::Subcommand;
use dyckr_cli::CacheCommand;
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum KwyckrCommand {
    #[command(about = "Build client and native artifacts", display_order = 3)]
    Bundle(Box<BundleArgs>),
    #[command(about = "Rewrite-internal deterministic build command", hide = true)]
    Build(BuildArgs),
    #[command(about = "Generate a native host application", display_order = 4)]
    NativeBundle(NativeBundleArgs),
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
    #[command(
        about = "Find what a project must change for this release, and apply the automatic fixes"
    )]
    Migrate {
        #[command(subcommand)]
        command: MigrateCommand,
    },
}
