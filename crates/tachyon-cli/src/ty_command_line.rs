use clap::{CommandFactory, Parser, Subcommand};
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use tachyon_core::{ComposedTypes, Failure, method_coverage::RecordedCalls};

use crate::CliFailure;
use crate::backend_launch::BackendLaunch;
use crate::child_backend::ChildBackend;
use crate::shutdown::{LongRunningCommand, ShutdownSignals};
use crate::split_server::SplitServer;
use crate::test_output::TestOutput;
use crate::ty_host::TyHost;
use dyckr_cli::{CacheCommand, DiagnosticFormat, TestResults};
use kwyckr_cli::{
    AddCommand, AddWhat, ApiCommand, BuildArgs, BuildCommand, BuildTarget, BundleArgs,
    BundleCommand, ClientTestRunner, DevOptions, DevPreview, DevServe, DoctorArgs, InitArgs,
    InitCommand, MigrateCommand, NativeBundleArgs, NativeBundleCommand, PreviewSwitches, ServeLoop,
    ServeRequest, ServingPolicy, ToolStep, TypesCommand,
};
use kyckr_cli::{HandlerCommand, ServerTestRunner};

#[derive(Debug, Parser)]
#[command(
    name = "ty",
    version = tachyon_contracts::PRODUCT_VERSION,
    about = "Tachyon CLI",
    disable_version_flag = true,
    disable_help_subcommand = true,
    help_template = "ty {version} — Tachyon CLI\n\nUsage: ty <command> [options]\n\nCommands:\n  init [name]        Create a new Tachyon app (asks questions in a terminal)\n  add                Add a language, a target or an example to an app\n  preview            Development server: Tac, Yon, or both\n  start              Serve a built bundle with Yon in production\n  bundle             Build client + native artifacts\n  bundle --native    Stage the native host without packaging\n  serve              Compatibility development-server command\n  cache [status|clean] Inspect or clear standalone runtime cache\n  test               Run the project's Test units\n  types              Write TypeScript globals for composed classes\n  doctor             Check this machine's toolchains for a project\n  api freeze         Save the API baseline that later builds compare against\n  migrate [check|fix] Find and fix what a project must change for this release\n\nRun 'ty <command> --help' for command-specific options.\n"
)]
struct Cli {
    #[arg(short = 'v', long = "version", global = true)]
    version: bool,
    #[arg(short = 'V', global = true, hide = true)]
    version_upper: bool,
    #[arg(long, global = true, value_enum, default_value_t = DiagnosticFormat::Human)]
    diagnostic_format: DiagnosticFormat,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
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
    Dev {
        #[arg(help = "Tachyon project root", default_value = ".")]
        project: PathBuf,
        #[arg(help = "Interface address", long, visible_alias = "hostname")]
        host: Option<String>,
        #[arg(help = "TCP port; zero requests an ephemeral port", long)]
        port: Option<u16>,
        #[arg(help = "Explicitly permit exposure beyond the local machine", long)]
        allow_non_loopback: bool,
        #[arg(help = "Project-relative output directory", long)]
        out_dir: Option<PathBuf>,
        #[arg(help = "Do not rebuild when sources change", long)]
        no_watch: bool,
        #[arg(
            help = "Keep running the old ty after the ty file on disk changes",
            long
        )]
        no_self_restart: bool,
        #[arg(long, hide = true)]
        check_project: bool,
        #[arg(long, hide = true)]
        backend: bool,
        #[arg(long, hide = true, requires = "backend")]
        production: bool,
        #[arg(help = "Serve the existing bundle without compiling it first", long)]
        no_bundle: bool,
        #[arg(
            help = "Compatibility alias; source watching is already enabled by default",
            long,
            hide = true
        )]
        bundle_watch: bool,
    },
    #[command(about = "Serve an existing bundle and supervised Yon handlers without rebuilding")]
    Start {
        #[arg(help = "Tachyon project root", default_value = ".")]
        project: PathBuf,
        #[arg(help = "Interface address", long, visible_alias = "hostname")]
        host: Option<String>,
        #[arg(help = "TCP port; zero requests an ephemeral port", long)]
        port: Option<u16>,
        #[arg(help = "Explicitly permit exposure beyond the local machine", long)]
        allow_non_loopback: bool,
        #[arg(help = "Project-relative existing output directory", long)]
        out_dir: Option<PathBuf>,
    },
    #[command(
        about = "Run the Tac/Yon development server, or preview an existing static bundle",
        display_order = 5
    )]
    Preview {
        #[arg(help = "Tachyon project root", default_value = ".")]
        project: PathBuf,
        #[arg(help = "Interface address", long, visible_alias = "hostname")]
        host: Option<String>,
        #[arg(help = "TCP port; zero requests an ephemeral port", long)]
        port: Option<u16>,
        #[arg(help = "Explicitly permit exposure beyond the local machine", long)]
        allow_non_loopback: bool,
        #[arg(
            help = "Project-relative output directory",
            long,
            default_value = "dist"
        )]
        out_dir: PathBuf,
        #[arg(
            help = "Preview existing static files only, without building or running Yon",
            long = "static"
        )]
        static_only: bool,
        #[arg(
            help = "Rebuild the selected target when sources change",
            long,
            visible_alias = "bundle-watch"
        )]
        watch: bool,
        #[arg(
            help = "Keep running the old ty after the ty file on disk changes",
            long
        )]
        no_self_restart: bool,
        #[arg(long, hide = true)]
        check_project: bool,
        #[arg(
            help = "Target to preview. A native target builds the app, opens it against the development server and sends it hot updates; with --static, serves the built app's web bundle instead",
            long,
            value_enum
        )]
        target: Option<BuildTarget>,
        #[arg(
            help = "Compatibility switch; the rewrite preview does not require native toolchains",
            long,
            hide = true
        )]
        skip_native_checks: bool,
    },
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

pub async fn run() {
    tachyon_core::EgressLaunch::run_if_requested();
    let cli = Cli::parse();
    if cli.version || cli.version_upper {
        println!("{}", tachyon_contracts::PRODUCT_VERSION);
        return;
    }
    let Some(command) = &cli.command else {
        let mut root = Cli::command();
        let _ = root.print_help();
        println!();
        std::process::exit(1);
    };
    let result = execute(command).await;
    if let Err(failure) = result {
        cli.diagnostic_format.print_failure(&failure);
        std::process::exit(1);
    }
}

async fn execute(command: &Command) -> Result<(), Failure> {
    match command {
        Command::Init(args) => InitCommand::run(
            &args.target,
            args.name.as_deref(),
            &args.choices,
            &TyHost::HOST,
        ),
        Command::Add { what } => AddCommand::run(what, &TyHost::HOST),
        Command::Bundle(args) => BundleCommand::execute(args, &TyHost::HOST).await,
        Command::Build(args) => BuildCommand::execute(args, &TyHost::HOST).await,
        Command::NativeBundle(args) => NativeBundleCommand::execute(args, &TyHost::HOST).await,
        Command::Dev { .. } => execute_dev_command(command).await,
        Command::Start { .. } => execute_start_command(command).await,
        Command::Preview { .. } => execute_preview_command(command).await,
        Command::Doctor(args) => {
            if args.install.install {
                ToolStep {
                    host: &TyHost::HOST,
                }
                .install_for_project(&args.project, args.install.yes)?;
            }
            execute_doctor(&args.project, args.json, args.release)
        }
        Command::Cache { command } => CacheCommand::run(command.as_ref()),
        Command::Test { project, coverage } => execute_test(project, *coverage).await,
        Command::Types { project } => TypesCommand::execute(project),
        Command::Api { command } => command.execute(),
        Command::Handler { command } => command.execute().await,
        Command::Migrate { command } => command.execute(),
        Command::Help { command } => {
            execute_help(command.as_deref());
            Ok(())
        }
    }
}

fn execute_help(command: Option<&str>) {
    let mut root = Cli::command();
    if let Some(name) = command
        && let Some(subcommand) = root.find_subcommand_mut(name)
    {
        let _ = subcommand.print_long_help();
        println!();
        return;
    }
    let _ = root.print_long_help();
    println!();
}

async fn execute_dev_command(command: &Command) -> Result<(), Failure> {
    let Command::Dev {
        project,
        host,
        port,
        allow_non_loopback,
        out_dir,
        no_watch,
        no_bundle,
        no_self_restart,
        check_project,
        backend,
        production,
        ..
    } = command
    else {
        unreachable!();
    };
    if *backend && !*check_project {
        return crate::backend_serve::BackendServe::run(
            project,
            (host.as_deref(), *port),
            *allow_non_loopback,
            BackendLaunch::kind(*production),
        )
        .await;
    }
    let launch = BackendLaunch::new(
        SplitServer::executable()?,
        BackendLaunch::kind(ServingPolicy::node_production()),
    );
    DevServe {
        request: serve_request(project, host.as_ref(), *port, *allow_non_loopback),
        out_dir: out_dir.clone(),
        policy: ServingPolicy::serve(*no_watch, *no_bundle, *no_self_restart),
        check_project: *check_project,
        source: ChildBackend { launch },
    }
    .run()
    .await
}

async fn execute_start_command(command: &Command) -> Result<(), Failure> {
    let Command::Start {
        project,
        host,
        port,
        allow_non_loopback,
        out_dir,
    } = command
    else {
        unreachable!();
    };
    let request = serve_request(project, host.as_ref(), *port, *allow_non_loopback);
    let (project, application) = ChildBackend::joined_application(&request)?;
    let policy = ServingPolicy {
        watch: false,
        build: false,
        self_restart: false,
        command: LongRunningCommand::Start,
    };
    let output = DevOptions::default_output(out_dir.clone());
    let options = DevOptions {
        host: application.host().unwrap_or(IpAddr::from([127, 0, 0, 1])),
        port: application.port().unwrap_or(8080),
        allow_non_loopback: *allow_non_loopback,
        output: &output,
        policy,
    }
    .server_options();
    tachyon_core::cache::ensure_runtime()?;
    let server = crate::start_server::StartServer::bind(&project, &options, application).await?;
    let shutdown = ShutdownSignals::install(policy.command);
    ServeLoop::run(server, policy, shutdown.wait()).await
}

async fn execute_preview_command(command: &Command) -> Result<(), Failure> {
    let Command::Preview {
        project,
        host,
        port,
        allow_non_loopback,
        out_dir,
        static_only,
        watch,
        no_self_restart,
        check_project,
        target,
        ..
    } = command
    else {
        unreachable!();
    };
    DevPreview {
        request: serve_request(project, host.as_ref(), *port, *allow_non_loopback),
        switches: PreviewSwitches {
            out_dir: out_dir.clone(),
            static_only: *static_only,
            watch: *watch,
            no_self_restart: *no_self_restart,
        },
        check_project: *check_project,
        target: *target,
        host: TyHost::HOST,
        source: ChildBackend {
            launch: BackendLaunch::development(SplitServer::executable()?),
        },
    }
    .run()
    .await
}

fn serve_request(
    project: &Path,
    host: Option<&String>,
    port: Option<u16>,
    allow_non_loopback: bool,
) -> ServeRequest {
    ServeRequest {
        project: project.to_path_buf(),
        host: host.cloned(),
        port,
        allow_non_loopback,
    }
}

pub(crate) async fn record_test_calls(project: &Path) -> Result<RecordedCalls, Failure> {
    ComposedTypes::write(project)?;
    RecordedCalls::invalidate(project)?;
    let mut calls = match run_test_units(project, TestOutput::Quiet).await? {
        Some(results) => results.preview_calls()?,
        None => RecordedCalls::default(),
    };
    calls.set_successful(true);
    calls.write(project)?;
    Ok(calls)
}

fn execute_doctor(project: &PathBuf, json: bool, release: bool) -> Result<(), Failure> {
    let report = tachyon_core::doctor::DoctorReport::check_for_release(project, release)?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).unwrap_or_else(|_| String::from("{}"))
        );
    } else {
        print!("{}", report.to_text());
    }
    if !report.is_ready() {
        let _ = std::io::stdout().flush();
        std::process::exit(1);
    }
    Ok(())
}

async fn execute_test(project: &Path, coverage: bool) -> Result<(), Failure> {
    let resolved = project.canonicalize().map_err(|error| {
        CliFailure::create(
            2021,
            format!("Cannot resolve the project directory: {error}"),
            "Pass a directory that exists, or run the command inside the project.",
        )
    })?;
    let project = resolved.as_path();
    print_simpler_forms(project);
    ComposedTypes::write(project)?;
    RecordedCalls::invalidate(project)?;
    let Some(results) = run_test_units(project, TestOutput::Terminal).await? else {
        println!("No test units found. Place <Name>Test.<ext> under server/tests or client/tests.");
        return Ok(());
    };
    results.finish(project, coverage)
}

async fn run_test_units(
    project: &Path,
    output: TestOutput,
) -> Result<Option<TestResults>, Failure> {
    let units = ServerTestRunner::units(project);
    let client = tachyon_core::client_tests::units(project, "client");
    if units.is_empty() && client.is_empty() {
        return Ok(None);
    }
    let mut results = TestResults::new(output);
    ServerTestRunner::run(project, &units, &mut results).await?;
    for relative in client {
        ClientTestRunner::run_unit(project, &relative, &mut results);
    }
    Ok(Some(results))
}

fn print_simpler_forms(project: &Path) {
    eprint!("{}", tachyon_core::SimplerForms::report(project));
}
