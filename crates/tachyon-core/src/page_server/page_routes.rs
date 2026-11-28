use super::StaticFiles;
use crate::Project;
use crate::project::RouteNode;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) struct PageRoutes;

impl PageRoutes {
    pub(crate) fn of_project(project: &Project) -> Vec<String> {
        project
            .route_graph()
            .routes()
            .iter()
            .filter(|route| route.source_path().is_some())
            .map(|route| String::from(route.route()))
            .collect()
    }

    pub(crate) fn with_app_pages(
        pages: Vec<String>,
        project: &Project,
        output_directory: &Path,
    ) -> Vec<String> {
        let known: BTreeSet<&str> = project
            .route_graph()
            .routes()
            .iter()
            .map(RouteNode::route)
            .collect();
        let built = StaticFiles::preview_route_patterns(output_directory);
        let mut all = pages;
        all.extend(
            built
                .into_iter()
                .filter(|route| !known.contains(route.as_str())),
        );
        all
    }
}
