use super::{DevServerOptions, HotUpdateHub};
use crate::tool_restart::ToolRestart;
use crate::{BuildResult, Project};

pub(crate) struct WatchSetup;

impl WatchSetup {
    pub(crate) fn hot_updates(
        project: &Project,
        options: &DevServerOptions,
        build: Option<&BuildResult>,
    ) -> HotUpdateHub {
        let build_id = build.map(|result| String::from(result.sha256()));
        let origin = options
            .native
            .as_ref()
            .map(crate::DevelopmentOrigin::origin);
        HotUpdateHub::new(build_id, project.root()).reached_from(origin)
    }

    pub(crate) fn tool_restart(options: &DevServerOptions) -> Option<ToolRestart> {
        let executable = options.restart_executable.clone().filter(|_| options.watch);
        executable.map(|executable| {
            ToolRestart::watch(
                executable,
                options.restart_check_arguments.clone(),
                env!("CARGO_PKG_VERSION"),
            )
        })
    }

    pub(crate) const fn rebuilds_first(
        options: &DevServerOptions,
        build: Option<&BuildResult>,
    ) -> bool {
        options.build && build.is_none()
    }
}
