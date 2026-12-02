use crate::Project;
use crate::project::RouteNode;
use std::sync::Arc;
use yckr_source::handler_declaration::DeclaredHandler;

#[derive(Clone, Debug)]
pub(crate) struct DeclaredRoute {
    pub(crate) route: String,
    pub(crate) mapping: Arc<yckr_core::plan::Route>,
}

impl DeclaredRoute {
    pub(crate) fn discover(project: &Project) -> Vec<Self> {
        project
            .route_graph()
            .routes()
            .iter()
            .flat_map(Self::from_route_node)
            .collect()
    }

    fn from_route_node(route: &RouteNode) -> Vec<Self> {
        route
            .handlers()
            .iter()
            .flat_map(|handler| Self::mapped(route.route(), handler.source()))
            .collect()
    }

    fn mapped(pattern: &str, handler: &DeclaredHandler) -> Vec<Self> {
        handler
            .routes()
            .iter()
            .filter(|mapping| mapping.pattern.as_deref() == Some(pattern))
            .map(|mapping| Self {
                route: String::from(pattern),
                mapping: Arc::new(mapping.clone()),
            })
            .collect()
    }
}
