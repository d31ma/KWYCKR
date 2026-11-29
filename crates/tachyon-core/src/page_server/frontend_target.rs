#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrontendTarget {
    Watched,
    Backend,
    SharedBackend,
    Framework,
    File,
    SharedPage,
}

impl FrontendTarget {
    pub(crate) const fn of_http_route(shared: bool, page: bool) -> Self {
        match (shared, page) {
            (_, true) => Self::SharedPage,
            (true, false) => Self::SharedBackend,
            (false, false) => Self::Backend,
        }
    }
}
