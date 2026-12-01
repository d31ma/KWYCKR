use crate::cli_http_method::CliHttpMethod;
use crate::header_argument::HeaderArgument;
use clap::Subcommand;
use dyckr_cli::{CliFailure, CommandWords};
use kyckr::{
    ApplicationConfig, EnvironmentPolicy, Failure, HandlerCancellation, HandlerRuntimePrograms,
    HandlerSource, HandlerSupervisor, HandlerSupervisorOptions, RouteInvocation,
};
use std::io::Write as _;
use std::path::PathBuf;
use std::time::Duration;
use tachyon_contracts::{HandlerBody, HandlerBodyEncoding, HandlerRequest, HttpMethod};

#[derive(Debug, Subcommand)]
pub enum HandlerCommand {
    #[command(
        about = "Invoke one Yon handler through Handler Protocol v1",
        long_about = "Invoke one Yon handler through Handler Protocol v1.\n\nFor an annotated controller, the command binds @FromPath, @FromQuery, @FromHeader, @FromCookie and @FromBody arguments with the same code as the server, from --target (or --route when there is no --target), --header and --body. A value that does not match its model gets the same 400 answer as the server, and the controller does not run. A plain Handler gets the request without arguments.\n\nThis is a local operator tool. It does not run the identity provider, the route access rules (@Public, @SignedIn, @Allow) or the root middleware, so it can call routes that the server would refuse. It has no identity to give, so a route method with a @FromIdentity parameter does not run here: the command answers 400 with the part `identity`."
    )]
    Invoke {
        #[arg(help = "Project-relative controller or worker source file")]
        source: PathBuf,
        #[arg(help = "Tachyon project root", long, default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Canonical route supplied to the handler",
            long,
            default_value = "/"
        )]
        route: String,
        #[arg(
            help = "Concrete request target with an optional query, for example /items/42?limit=3; the matching route is found from it",
            long,
            conflicts_with = "route"
        )]
        target: Option<String>,
        #[arg(help = "Uppercase HTTP method", long, value_enum, ignore_case = true, default_value_t = CliHttpMethod::Get)]
        method: CliHttpMethod,
        #[arg(
            help = "Stable request correlation identifier",
            long,
            default_value = "cli_request"
        )]
        request_id: String,
        #[arg(help = "Optional UTF-8 request body", long)]
        body: Option<String>,
        #[arg(
            help = "Repeated Handler Protocol header in `name=value` form",
            long = "header"
        )]
        headers: Vec<HeaderArgument>,
        #[arg(help = "Complete invocation deadline in milliseconds", long, default_value_t = 30_000, value_parser = clap::value_parser!(u64).range(1..=300_000))]
        timeout_ms: u64,
        #[arg(
            help = "Environment variable the handler may inherit; ty's own TAC_*, TACHYON_*, YON_* and proxy variables are refused",
            long = "allow-env"
        )]
        allow_environment: Vec<String>,
        #[arg(
            help = "Decorator-capable JavaScript executable name or path (node, or bun when only Bun is installed)",
            long
        )]
        javascript_runtime: Option<PathBuf>,
        #[arg(help = "`CPython` executable name or path", long)]
        python_runtime: Option<PathBuf>,
        #[arg(help = "Ruby executable name or path", long)]
        ruby_runtime: Option<PathBuf>,
    },
}

impl HandlerCommand {
    pub async fn execute(&self, words: CommandWords) -> Result<(), Failure> {
        let Self::Invoke {
            source,
            project,
            method,
            ..
        } = self;
        let (source, application) = HandlerSource::discover_with_application(project, source)?;
        if source.streams_method(HttpMethod::from(*method)) {
            return Err(CliFailure::create(
                2006,
                "handler invoke cannot represent a multi-frame generator response.",
                format!(
                    "Use {} preview or {} start and request this method over HTTP/SSE.",
                    words.both, words.both
                ),
            ));
        }
        let supervisor = self.supervisor(application)?;
        let request = self.request();
        let cancellation = Self::cancellation();
        let response = Box::pin(RouteInvocation::new(&source, &supervisor).invoke(
            request,
            self.target(),
            &cancellation,
        ))
        .await?;
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        if serde_json::to_writer_pretty(&mut lock, &response).is_err() {
            return Ok(());
        }
        let _newline_result = writeln!(lock);
        Ok(())
    }

    fn supervisor(&self, application: ApplicationConfig) -> Result<HandlerSupervisor, Failure> {
        let Self::Invoke {
            allow_environment,
            javascript_runtime,
            python_runtime,
            ruby_runtime,
            timeout_ms,
            ..
        } = self;
        let environment = EnvironmentPolicy::from_operator_names(allow_environment.clone())?;
        let mut runtimes = HandlerRuntimePrograms::default();
        if let Some(javascript_runtime) = javascript_runtime {
            runtimes.javascript.clone_from(javascript_runtime);
        }
        if let Some(python_runtime) = python_runtime {
            runtimes.python.clone_from(python_runtime);
        }
        if let Some(ruby_runtime) = ruby_runtime {
            runtimes.ruby.clone_from(ruby_runtime);
        }
        let mut options = HandlerSupervisorOptions::from_environment()?;
        options.default_timeout = Duration::from_millis(*timeout_ms);
        options.runtimes = runtimes;
        options.environment = environment;
        options.application = application;
        HandlerSupervisor::new(options)
    }

    fn target(&self) -> Option<&str> {
        let Self::Invoke { target, .. } = self;
        target.as_deref()
    }

    fn request(&self) -> HandlerRequest {
        let Self::Invoke {
            request_id,
            route,
            method,
            timeout_ms,
            headers,
            body,
            ..
        } = self;
        let mut request =
            HandlerRequest::route(request_id.clone(), route.clone(), HttpMethod::from(*method));
        request.deadline_ms = Some(*timeout_ms);
        for header in headers {
            request
                .headers
                .entry(header.name.clone())
                .or_default()
                .push(header.value.clone());
        }
        request.body = body.as_ref().map(|data| HandlerBody {
            encoding: HandlerBodyEncoding::Utf8,
            data: data.clone(),
        });
        request
    }

    fn cancellation() -> HandlerCancellation {
        let cancellation = HandlerCancellation::default();
        let signal = cancellation.clone();
        tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                signal.cancel();
            }
        });
        cancellation
    }
}
