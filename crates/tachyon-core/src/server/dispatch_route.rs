use crate::Project;
use crate::handler::HandlerSource;
use crate::project::RouteNode;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(in crate::server) struct DispatchRoute {
    pub(in crate::server) route: String,
    pub(in crate::server) handler: HandlerSource,
    pub(in crate::server) mapping: Arc<dyckr::plan::Route>,
}

impl DispatchRoute {
    pub(in crate::server) fn with_app_pages(
        pages: Vec<String>,
        project: &Project,
        output_directory: &std::path::Path,
    ) -> Vec<String> {
        let known: std::collections::BTreeSet<&str> = project
            .route_graph()
            .routes()
            .iter()
            .map(RouteNode::route)
            .collect();
        let built = super::static_files::StaticFiles::preview_route_patterns(output_directory);
        let mut all = pages;
        all.extend(
            built
                .into_iter()
                .filter(|route| !known.contains(route.as_str())),
        );
        all
    }

    pub(in crate::server) fn discover(
        prepared: &crate::handler::PreparedProject,
    ) -> (Vec<Self>, Vec<String>) {
        let project = prepared.project();
        let page_routes = project
            .route_graph()
            .routes()
            .iter()
            .filter(|route| route.source_path().is_some())
            .map(|route| String::from(route.route()))
            .collect();
        let routes = project
            .route_graph()
            .routes()
            .iter()
            .flat_map(|route| Self::from_route_node(prepared, route))
            .collect();
        (routes, page_routes)
    }

    fn from_route_node(prepared: &crate::handler::PreparedProject, route: &RouteNode) -> Vec<Self> {
        route
            .handlers()
            .iter()
            .flat_map(|handler| Self::mapped(route.route(), prepared.source(handler.source())))
            .collect()
    }

    fn mapped(pattern: &str, handler: &HandlerSource) -> Vec<Self> {
        handler
            .routes()
            .iter()
            .filter(|mapping| mapping.pattern.as_deref() == Some(pattern))
            .map(|mapping| Self {
                route: String::from(pattern),
                handler: handler.clone(),
                mapping: Arc::new(mapping.clone()),
            })
            .collect()
    }
}
