#[derive(Clone)]
pub struct BackendLink {
    pub port: u16,
    pub secret: String,
}

impl std::fmt::Debug for BackendLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BackendLink")
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}
