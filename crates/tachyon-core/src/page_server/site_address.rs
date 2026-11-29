use crate::Failure;
use crate::server::DevServerOptions;
use dyckr_serve::server_listener::ServerListener;

pub(crate) struct SiteAddress;

impl SiteAddress {
    pub(crate) const SERVER_NAME: &'static str = "development server";

    pub(crate) fn validate_exposure(options: &DevServerOptions) -> Result<(), Failure> {
        ServerListener::validate_exposure(
            options.host,
            options.allow_non_loopback,
            Self::SERVER_NAME,
        )
    }

    pub(crate) fn app_origins(
        options: &DevServerOptions,
        application: &crate::ApplicationConfig,
    ) -> dyckr::safety::AppOrigins {
        options.native.as_ref().map_or_else(
            || application.app_origins().clone(),
            |native| application.app_origins().with_origin(native.app_origin()),
        )
    }

    pub(crate) fn public_host(
        options: &DevServerOptions,
        application: &crate::ApplicationConfig,
    ) -> crate::ServerHost {
        application
            .server_host()
            .filter(|host| host.address() == options.host)
            .cloned()
            .unwrap_or_else(|| options.host.into())
    }
}
