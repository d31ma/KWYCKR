use crate::advice_report::AdviceReport;
use crate::backend_source::BackendSource;
use crate::native_app_keeper::NativeAppKeeper;
use crate::resilient_serve::ResilientServe;
use crate::serve_request::ServeRequest;
use crate::serving_policy::ServingPolicy;
use kwyckr::KwyckrCode;
use kwyckr::{ApplicationConfig, DevelopmentOrigin, Failure};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use tokio::sync::watch;
use yckr_cli::CliFailure;
use yckr_contracts::NativeTarget;

pub struct NativePreview<B: BackendSource> {
    pub request: ServeRequest,
    pub target: NativeTarget,
    pub advice: AdviceReport,
    pub allow_untested: bool,
    pub simulator: Option<String>,
    pub source: B,
}

impl<B: BackendSource + 'static> NativePreview<B> {
    const DEFAULT_PORT: u16 = 3000;
    const PAGE_OUTPUT: &'static str = "dist/preview/pages";
    const REFUSED: u16 = 1301;
    const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    pub async fn run(self) -> Result<(), Failure> {
        let development = self.development_origin()?;
        let (stop, stopped) = watch::channel(false);
        let app = tokio::spawn(NativeAppKeeper::keep_running(
            self.request.project.clone(),
            development.clone(),
            stopped,
            (B::TOOL, self.simulator.clone()),
        ));
        let served = Box::pin(self.serve(development)).await;
        stop.send_replace(true);
        let _kept = app.await;
        served
    }

    async fn serve(self, development: DevelopmentOrigin) -> Result<(), Failure> {
        ResilientServe {
            request: self.request,
            output: PathBuf::from(Self::PAGE_OUTPUT).join(
                yckr_core::native_companion::native_target_directory(self.target),
            ),
            policy: ServingPolicy::preview(false, self.allow_untested),
            default_port: Self::DEFAULT_PORT,
            advice: self.advice,
            native: Some(development),
            source: self.source,
        }
        .run()
        .await
    }

    fn development_origin(&self) -> Result<DevelopmentOrigin, Failure> {
        let application = self
            .source
            .application(&self.request)
            .ok()
            .map(|(_, application)| application);
        let address = application
            .as_ref()
            .and_then(ApplicationConfig::host)
            .unwrap_or(Self::LOOPBACK);
        let port = application
            .as_ref()
            .and_then(ApplicationConfig::port)
            .or(self.request.port)
            .unwrap_or(Self::DEFAULT_PORT);
        let remote = !address.is_loopback() & !address.is_unspecified();
        [
            (port == 0).then(Self::port_refusal),
            remote.then(Self::host_refusal),
        ]
        .into_iter()
        .flatten()
        .next()
        .map_or_else(|| Ok(DevelopmentOrigin::new(self.target, port)), Err)
    }

    fn port_refusal() -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::REFUSED),
            "The native preview needs a fixed port, because the app is built to reach it.",
            "Pass --port with a free port number, such as --port 3000.",
        )
    }

    fn host_refusal() -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::REFUSED),
            "The native preview app reaches the development server on this machine's loopback address.",
            "Use a loopback host such as 127.0.0.1, or leave out --host.",
        )
    }
}
