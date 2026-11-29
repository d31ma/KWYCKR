use super::{AccessLog, CrossOrigin, DevServerOptions, Dispatch, ForwardedHeaders, HostGuard};
use crate::Failure;
use crate::backend_secret::BackendSecret;
use axum::Router;
use dyckr::failure::diagnostic;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

pub(in crate::server) enum ServerMode {
    Site,
    Backend(Arc<BackendSecret>),
}

impl ServerMode {
    const SITE_NAME: &'static str = "development server";
    const BACKEND_NAME: &'static str = "backend server";
    const WATCH_REFUSED_CODE: u16 = 1303;

    pub(in crate::server) fn options(&self, options: &DevServerOptions) -> DevServerOptions {
        match self {
            Self::Site => options.clone(),
            Self::Backend(_) => Self::backend_options(options),
        }
    }

    pub(in crate::server) fn refuse_watching(options: &DevServerOptions) -> Result<(), Failure> {
        options.watch.then(Self::watch_refusal).map_or(Ok(()), Err)
    }

    fn watch_refusal() -> Failure {
        Failure::one(diagnostic(
            Self::WATCH_REFUSED_CODE,
            "The single-process DevServer does not watch sources any more.",
            Some(String::from(
                "Watching belongs to FrontendServer with a backend (ty dev starts both); bind DevServer with watch set to false.",
            )),
            None,
        ))
    }

    pub(in crate::server) const fn serves_pages(&self) -> bool {
        matches!(self, Self::Site)
    }

    pub(in crate::server) const fn server_name(&self) -> &'static str {
        match self {
            Self::Site => Self::SITE_NAME,
            Self::Backend(_) => Self::BACKEND_NAME,
        }
    }

    pub(in crate::server) fn page_routes(&self, page_routes: Vec<String>) -> Vec<String> {
        match self {
            Self::Site => page_routes,
            Self::Backend(_) => Vec::new(),
        }
    }

    pub(in crate::server) fn router(
        &self,
        dispatch: Dispatch,
        hosts: &dyckr::safety::DeclaredHosts,
        layers: (HostGuard, ForwardedHeaders, CrossOrigin),
    ) -> Router {
        match self {
            Self::Site => {
                let (guard, edge, cross) = layers;
                AccessLog::wrap(dispatch.into_router(hosts, guard, edge, cross))
            }
            Self::Backend(secret) => dispatch.into_backend_router(Arc::clone(secret)),
        }
    }

    fn backend_options(options: &DevServerOptions) -> DevServerOptions {
        DevServerOptions {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 0,
            watch: false,
            build: false,
            restart_executable: None,
            native: None,
            ..options.clone()
        }
    }
}
