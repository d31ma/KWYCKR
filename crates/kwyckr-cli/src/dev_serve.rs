use crate::advice_report::AdviceReport;
use crate::backend_source::BackendSource;
use crate::dev_options::DevOptions;
use crate::resilient_serve::ResilientServe;
use crate::serve_request::ServeRequest;
use crate::serving_policy::ServingPolicy;
use kwyckr::Failure;
use std::path::PathBuf;

pub struct DevServe<B: BackendSource> {
    pub request: ServeRequest,
    pub out_dir: Option<PathBuf>,
    pub policy: ServingPolicy,
    pub check_project: bool,
    pub source: B,
}

impl<B: BackendSource + 'static> DevServe<B> {
    const DEFAULT_PORT: u16 = 8080;

    pub async fn run(self) -> Result<(), Failure> {
        let check_project = self.check_project;
        let serve = ResilientServe {
            request: self.request,
            output: DevOptions::default_output(self.out_dir),
            policy: self.policy,
            default_port: Self::DEFAULT_PORT,
            advice: AdviceReport::none(),
            native: None,
            source: self.source,
        };
        Self::chosen(check_project, &serve).await
    }

    async fn chosen(check_project: bool, serve: &ResilientServe<B>) -> Result<(), Failure> {
        match (check_project, serve.policy.watch) {
            (true, _) => serve.check(),
            (false, true) => serve.run().await,
            (false, false) => serve.run_once().await,
        }
    }
}
