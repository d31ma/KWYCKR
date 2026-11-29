use tachyon_core::{
    ApplicationConfig, BackendLink, BackendSecret, DevServer, Failure, Project, ServerKind,
};

#[derive(Clone)]
pub(crate) struct LocalStart {
    project: Project,
    application: ApplicationConfig,
}

impl LocalStart {
    pub(crate) const fn new(project: Project, application: ApplicationConfig) -> Self {
        Self {
            project,
            application,
        }
    }

    pub(crate) async fn bind(&self) -> Result<(DevServer, BackendLink), Failure> {
        let secret = String::from(BackendSecret::fresh()?.text());
        let backend = DevServer::bind_backend(
            &self.project,
            ServerKind::Production,
            self.application.clone(),
            secret.clone(),
        )
        .await?;
        let link = BackendLink {
            port: backend.address().port(),
            secret,
        };
        Ok((backend, link))
    }
}
