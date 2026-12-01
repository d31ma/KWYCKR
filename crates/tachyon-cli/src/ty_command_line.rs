use clap::{CommandFactory, Parser, Subcommand};
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tachyon_core::{
    ApplicationConfig, ComposedTypes, DevServerOptions, Failure, PreviewServer,
    PreviewServerOptions, ServerHost, method_coverage::RecordedCalls,
};

use crate::CliFailure;
use crate::add_command::AddCommand;
use crate::add_what::AddWhat;
use crate::advice_report::AdviceReport;
use crate::coverage_gate::CoverageGate;
use crate::dev_serving::DevServing;
use crate::init_choices::InitChoices;
use crate::init_command::InitCommand;
use crate::resilient_serve::ResilientServe;
use crate::shutdown::{LongRunningCommand, ShutdownSignals};
use crate::split_server::SplitServer;
use crate::test_output::TestOutput;
use crate::ty_host::TyHost;
use dyckr_cli::{CacheCommand, DiagnosticFormat, TestResults};
use kwyckr_cli::{
    ApiCommand, BuildArgs, BuildCommand, BuildTarget, BundleArgs, BundleCommand, ClientTestRunner,
    EnvironmentValue, MigrateCommand, NativeBundleArgs, NativeBundleCommand, SourceFingerprint,
    TargetBuild, TargetList, TypesCommand,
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
    Init {
        #[arg(help = "Missing or empty target directory", default_value = ".")]
        target: PathBuf,
        #[arg(
            help = "Human-readable application name",
            long,
            visible_alias = "app-name"
        )]
        name: Option<String>,
        #[command(flatten)]
        choices: InitChoices,
    },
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
    Doctor {
        #[arg(help = "Tachyon project root", default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Emit the machine-readable report instead of the human summary",
            long
        )]
        json: bool,
        #[arg(
            help = "Offer to install each missing tool that Tachyon can install, then report",
            long,
            conflicts_with = "json"
        )]
        install: bool,
        #[arg(
            help = "With --install, install every missing tool without asking",
            long,
            requires = "install"
        )]
        yes: bool,
        #[arg(
            help = "Also need the tools that build and sign a release of each declared native target that this machine can build",
            long
        )]
        release: bool,
    },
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
        Command::Init {
            target,
            name,
            choices,
        } => InitCommand::run(target, name.as_deref(), choices),
        Command::Add { what } => AddCommand::run(what),
        Command::Bundle(args) => BundleCommand::execute(args, &TyHost::HOST).await,
        Command::Build(args) => BuildCommand::execute(args, &TyHost::HOST).await,
        Command::NativeBundle(args) => NativeBundleCommand::execute(args, &TyHost::HOST).await,
        Command::Dev { .. } => execute_dev_command(command).await,
        Command::Start { .. } => execute_start_command(command).await,
        Command::Preview { .. } => execute_preview_command(command).await,
        Command::Doctor {
            project,
            json,
            install,
            yes,
            release,
        } => {
            if *install {
                crate::tool_step::ToolStep::install_for_project(project, *yes)?;
            }
            execute_doctor(project, *json, *release)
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
    if *check_project {
        return application_for_server(project, host.as_deref(), *port, *allow_non_loopback)
            .map(|_| ());
    }
    if *backend {
        return crate::backend_serve::BackendServe::run(
            project,
            (host.as_deref(), *port),
            *allow_non_loopback,
            crate::backend_launch::BackendLaunch::kind(*production),
        )
        .await;
    }
    let output = out_dir
        .clone()
        .or_else(|| EnvironmentValue::path("TAC_DIST_PATH"))
        .unwrap_or_else(|| PathBuf::from("dist/web"));
    let node_production = std::env::var("NODE_ENV").is_ok_and(|value| value == "production");
    let policy = ServingPolicy {
        watch: !(*no_watch || node_production),
        build: !(*no_bundle || EnvironmentValue::truthy("YON_SKIP_BUNDLE") || node_production),
        self_restart: !no_self_restart,
        command: LongRunningCommand::Serve,
    };
    if policy.watch {
        return ResilientServe {
            project: project.clone(),
            host: host.clone(),
            port: *port,
            allow_non_loopback: *allow_non_loopback,
            output,
            policy,
            default_port: 8080,
            advice: AdviceReport::none(),
            native: None,
            backend: SplitServer::executable()?,
        }
        .run()
        .await;
    }
    let (project, application) =
        application_for_server(project, host.as_deref(), *port, *allow_non_loopback)?;
    let host = application.host().unwrap_or(IpAddr::from([127, 0, 0, 1]));
    let port = application.port().unwrap_or(8080);
    tachyon_core::cache::ensure_runtime()?;
    let options = dev_server_options(host, port, *allow_non_loopback, &output, policy);
    let launch = crate::backend_launch::BackendLaunch::new(
        SplitServer::executable()?,
        crate::backend_launch::BackendLaunch::kind(node_production),
    );
    let server = SplitServer::start(&launch, &project, &options, &application).await?;
    let shutdown = ShutdownSignals::install(policy.command);
    serve_dev_server(server, policy, shutdown.wait()).await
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
    let (project, application) =
        application_for_server(project, host.as_deref(), *port, *allow_non_loopback)?;
    let host = application.host().unwrap_or(IpAddr::from([127, 0, 0, 1]));
    let port = application.port().unwrap_or(8080);
    let output = out_dir
        .clone()
        .or_else(|| EnvironmentValue::path("TAC_DIST_PATH"))
        .unwrap_or_else(|| PathBuf::from("dist/web"));
    execute_serve(
        &project,
        host,
        port,
        *allow_non_loopback,
        &output,
        ServingPolicy {
            watch: false,
            build: false,
            self_restart: false,
            command: LongRunningCommand::Start,
        },
        application,
    )
    .await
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
    if *check_project {
        return application_for_server(project, host.as_deref(), *port, *allow_non_loopback)
            .map(|_| ());
    }
    let explicit_targets: Vec<_> = target.iter().copied().collect();
    let targets = TargetList::resolve(
        &explicit_targets,
        &["TAC_PREVIEW_TARGET", "TAC_TARGET"],
        Some(BuildTarget::Web),
    )?;
    let target = TargetList::require_one(&targets, "preview", &TyHost::HOST)?;
    let advice = AdviceReport::simpler_forms(project);
    if let Some(native) = target.native().filter(|_| !*static_only) {
        return crate::native_preview::NativePreview {
            project: project.clone(),
            host: host.clone(),
            port: *port,
            allow_non_loopback: *allow_non_loopback,
            target: native,
            advice,
        }
        .run()
        .await;
    }
    if target == BuildTarget::Web && !static_only {
        let output = if out_dir == Path::new("dist") {
            EnvironmentValue::path("TAC_DIST_PATH").unwrap_or_else(|| PathBuf::from("dist/web"))
        } else {
            out_dir.clone()
        };
        return ResilientServe {
            project: project.clone(),
            host: host.clone(),
            port: *port,
            allow_non_loopback: *allow_non_loopback,
            output,
            policy: ServingPolicy {
                watch: true,
                build: true,
                self_restart: !no_self_restart,
                command: LongRunningCommand::Preview,
            },
            default_port: 3000,
            advice,
            native: None,
            backend: SplitServer::executable()?,
        }
        .run()
        .await;
    }
    advice.start_once();
    execute_preview(
        project,
        resolve_host(host.as_deref(), &[])?,
        resolve_port(*port, &[], 3000)?,
        *allow_non_loopback,
        out_dir,
        *watch,
        target,
    )
    .await
}

pub(crate) async fn require_tested_methods(
    project: &Path,
    command: LongRunningCommand,
) -> Result<(), Failure> {
    if command != LongRunningCommand::Preview
        || std::env::var("TAC_ALLOW_UNTESTED").is_ok_and(|value| value == "1")
    {
        return Ok(());
    }
    let calls = match RecordedCalls::read_current(project) {
        Some(calls) => calls,
        None => record_test_calls(project).await?,
    };
    CoverageGate::refuse_untested(project, calls)
}

async fn record_test_calls(project: &Path) -> Result<RecordedCalls, Failure> {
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

#[derive(Clone, Copy)]
pub(crate) struct ServingPolicy {
    pub(crate) watch: bool,
    pub(crate) build: bool,
    pub(crate) self_restart: bool,
    pub(crate) command: LongRunningCommand,
}

pub(crate) fn application_for_server(
    project: &Path,
    host: Option<&str>,
    port: Option<u16>,
    allow_non_loopback: bool,
) -> Result<(tachyon_core::Project, ApplicationConfig), Failure> {
    let host = host
        .map(|value| resolve_host(Some(value), &[]))
        .transpose()?;
    if !allow_non_loopback
        && host
            .as_ref()
            .is_some_and(|host| !host.address().is_loopback())
    {
        return Err(CliFailure::create(
            1301,
            "Refusing to expose the server without explicit permission.",
            "Use a loopback host or pass --allow-non-loopback.",
        ));
    }
    let project =
        tachyon_core::PreparedProject::discover(project, &tachyon_core::PageChecks)?.into_project();
    let application = project.load_application_for_server(host, port)?;
    Ok((project, application))
}

async fn execute_serve(
    project: &tachyon_core::Project,
    host: IpAddr,
    port: u16,
    allow_non_loopback: bool,
    out_dir: &Path,
    policy: ServingPolicy,
    application: ApplicationConfig,
) -> Result<(), Failure> {
    tachyon_core::cache::ensure_runtime()?;
    let options = dev_server_options(host, port, allow_non_loopback, out_dir, policy);
    let server = crate::start_server::StartServer::bind(project, &options, application).await?;
    let shutdown = ShutdownSignals::install(policy.command);
    serve_dev_server(server, policy, shutdown.wait()).await
}

pub(crate) fn dev_server_options(
    host: IpAddr,
    port: u16,
    allow_non_loopback: bool,
    out_dir: &Path,
    policy: ServingPolicy,
) -> DevServerOptions {
    DevServerOptions {
        host,
        port,
        allow_non_loopback,
        output_directory: out_dir.to_path_buf(),
        watch: policy.watch,
        build: policy.build,
        restart_executable: policy
            .self_restart
            .then(std::env::current_exe)
            .and_then(Result::ok),
        native: None,
        restart_check_arguments: std::env::args_os()
            .skip(1)
            .chain([std::ffi::OsString::from("--check-project")])
            .collect(),
    }
}

pub(crate) const fn ready_label(command: LongRunningCommand) -> &'static str {
    match command {
        LongRunningCommand::Preview => "Tachyon preview ready",
        LongRunningCommand::Start => "Tachyon production server ready",
        _ => "Tachyon server ready",
    }
}

pub(crate) async fn serve_dev_server(
    server: impl DevServing,
    policy: ServingPolicy,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> Result<(), Failure> {
    println!("{} at {}", ready_label(policy.command), server.url());
    let mut stdout = std::io::stdout();
    if let Some(build) = server.build() {
        let _ = writeln!(stdout, "{}", build.timings_line());
    } else if policy.build {
        let _ = writeln!(
            stdout,
            "Serving the last build while the sources rebuild in the background."
        );
    }
    if policy.watch {
        let _ = writeln!(
            stdout,
            "Watching sources; open pages receive semantic hot updates."
        );
    }
    let _flush_result = std::io::stdout().flush();
    let tool_restart = server.tool_restart();
    let restart_requested = tool_restart.clone();
    let run_result = server
        .run_until(async move {
            let Some(restart_requested) = restart_requested else {
                shutdown.await;
                return;
            };
            tokio::select! {
                () = shutdown => {}
                () = restart_requested.requested() => {}
            }
        })
        .await;
    match tool_restart {
        Some(tool_restart) if tool_restart.is_requested() => {
            run_result?;
            Err(crate::restart::SelfRestart::replace_process(&tool_restart))
        }
        _ => run_result,
    }
}

async fn execute_preview(
    project: &Path,
    host: ServerHost,
    port: u16,
    allow_non_loopback: bool,
    out_dir: &Path,
    watch: bool,
    target: BuildTarget,
) -> Result<(), Failure> {
    let build_output = if watch {
        let build_output = preview_build_output(out_dir, target);
        execute_build(project, &build_output, false, target).await?;
        Some(build_output)
    } else {
        None
    };

    let root = resolve_preview_root(project, out_dir, target);
    let server = PreviewServer::bind(
        &root,
        &PreviewServerOptions {
            host: host.address(),
            port,
            allow_non_loopback,
            hosts: ApplicationConfig::load(project)
                .map(|application| application.hosts().to_vec())
                .unwrap_or_default(),
        },
    )
    .await?;
    let shutdown = ShutdownSignals::install(LongRunningCommand::Preview);
    let watcher = build_output.map(|build_output| {
        PreviewBundleWatcher::start(project.to_path_buf(), build_output, target)
    });
    let watcher_cancellation = watcher
        .as_ref()
        .map(PreviewBundleWatcher::cancellation_handle);
    println!(
        "Tachyon preview ready at {} ({})",
        host.url(server.address()),
        server.root().display()
    );
    if watch {
        let _ = writeln!(
            std::io::stdout(),
            "Watching sources and rebuilding the preview."
        );
    }
    let _flush_result = std::io::stdout().flush();
    let server_result = server
        .run_until(async move {
            shutdown.wait().await;
            if let Some(cancellation) = watcher_cancellation {
                cancellation.send_replace(true);
            }
        })
        .await;
    let watcher_result = if let Some(watcher) = watcher {
        watcher.cancel_and_join().await
    } else {
        Ok(())
    };
    server_result?;
    watcher_result
}

pub(crate) fn resolve_host(
    explicit: Option<&str>,
    environment_names: &[&str],
) -> Result<ServerHost, Failure> {
    let value = explicit.map(String::from).or_else(|| {
        environment_names.iter().find_map(|name| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
    });
    let Some(value) = value else {
        return Ok(ServerHost::from(IpAddr::from([127, 0, 0, 1])));
    };
    ServerHost::parse(&value).ok_or_else(|| {
        CliFailure::create(
            1302,
            format!("Invalid host address '{value}'."),
            "Use an IPv4 or IPv6 address, localhost, or a name under .localhost.",
        )
    })
}

fn resolve_port(
    explicit: Option<u16>,
    environment_names: &[&str],
    default: u16,
) -> Result<u16, Failure> {
    if let Some(port) = explicit {
        return Ok(port);
    }
    let Some((name, value)) = environment_names.iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(|value| (*name, value))
    }) else {
        return Ok(default);
    };
    value.parse().map_err(|_| {
        CliFailure::create(
            1302,
            format!("Invalid port '{value}' from {name}."),
            "Use a TCP port from 0 through 65535.",
        )
    })
}

struct PreviewBundleWatcher {
    cancellation: tokio::sync::watch::Sender<bool>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl PreviewBundleWatcher {
    fn start(project: PathBuf, out_dir: PathBuf, target: BuildTarget) -> Self {
        let (cancellation, mut cancelled) = tokio::sync::watch::channel(false);
        let mut fingerprint = SourceFingerprint::of(&project);
        let task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    biased;
                    () = preview_watcher_cancelled(&mut cancelled) => return,
                    () = tokio::time::sleep(Duration::from_millis(400)) => {}
                }
                let next = SourceFingerprint::of(&project);
                if next == fingerprint {
                    continue;
                }
                fingerprint = next;
                let build = execute_build(&project, &out_dir, false, target);
                tokio::pin!(build);
                tokio::select! {
                    biased;
                    () = preview_watcher_cancelled(&mut cancelled) => return,
                    result = &mut build => {
                        if let Err(failure) = result {
                            eprint!("{failure}");
                        }
                    }
                }
            }
        });
        Self {
            cancellation,
            task: Some(task),
        }
    }

    fn cancellation_handle(&self) -> tokio::sync::watch::Sender<bool> {
        self.cancellation.clone()
    }

    async fn cancel_and_join(mut self) -> Result<(), Failure> {
        self.cancellation.send_replace(true);
        let Some(task) = self.task.take() else {
            return Ok(());
        };
        task.await.map_err(|error| {
            CliFailure::create(
                1303,
                format!("Preview rebuild watcher stopped unexpectedly: {error}"),
                "Restart the preview server.",
            )
        })
    }
}

impl Drop for PreviewBundleWatcher {
    fn drop(&mut self) {
        self.cancellation.send_replace(true);
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

async fn preview_watcher_cancelled(cancelled: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        if *cancelled.borrow() {
            return;
        }
        if cancelled.changed().await.is_err() {
            return;
        }
    }
}

fn preview_build_output(out_dir: &Path, target: BuildTarget) -> PathBuf {
    if target == BuildTarget::Web && out_dir == Path::new("dist") {
        out_dir.join("web")
    } else {
        out_dir.to_path_buf()
    }
}

fn resolve_preview_root(project: &Path, out_dir: &Path, target: BuildTarget) -> PathBuf {
    let output = project.join(out_dir);
    let direct = output.join("index.html");
    if target != BuildTarget::Web && direct.is_file() {
        return output;
    }

    let target_name = match target {
        BuildTarget::Web | BuildTarget::All => "web",
        BuildTarget::Macos => "macos",
        BuildTarget::Ios => "ios",
        BuildTarget::Linux => "linux",
        BuildTarget::Windows => "windows",
        BuildTarget::Android => "android",
    };
    let target_root = output.join(target_name);
    for candidate in [target_root.join("web"), target_root.clone()] {
        if candidate.join("index.html").is_file() {
            return candidate;
        }
    }

    if let Ok(entries) = std::fs::read_dir(&target_root) {
        for app in entries.flatten().map(|entry| entry.path()) {
            for candidate in [
                app.join("WebBundle"),
                app.join("Contents/Resources/WebBundle"),
                app.join("Resources/WebBundle"),
            ] {
                if candidate.join("index.html").is_file() {
                    return candidate;
                }
            }
        }
    }

    if target == BuildTarget::Web && direct.is_file() {
        return output;
    }
    target_root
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

async fn execute_build(
    project: &Path,
    out_dir: &Path,
    no_incremental: bool,
    target: BuildTarget,
) -> Result<(), Failure> {
    let build = TargetBuild {
        host: &TyHost::HOST,
        project,
        no_incremental,
    };
    build.build(out_dir, target).await
}

fn print_simpler_forms(project: &Path) {
    eprint!("{}", tachyon_core::SimplerForms::report(project));
}
