use super::DevServerOptions;
use crate::KwyckrCode;
use crate::{BuildResult, Failure, Project, WebCompiler};
use futures_util::future::OptionFuture;
use std::path::{Path, PathBuf};
use yckr_core::failure::diagnostic;

pub(crate) struct SiteOutput;

impl SiteOutput {
    pub(crate) async fn prepare(
        project: &Project,
        options: &DevServerOptions,
    ) -> Result<(Option<BuildResult>, PathBuf), Failure> {
        let last_build = project.root().join(&options.output_directory);
        let serve_last_build = Self::serves_last_build(options, &last_build);
        let builds = Self::builds_before_serving(options, serve_last_build);
        let builder = options.site_builder();
        let build = OptionFuture::from(builds.then(|| builder.build(project)))
            .await
            .transpose()?;
        let output_directory = build.as_ref().map_or_else(
            || project.root().join(&options.output_directory),
            |result| result.output_directory().to_path_buf(),
        );
        Self::check_output_directory(&output_directory)?;
        Ok((build, output_directory))
    }

    fn serves_last_build(options: &DevServerOptions, last_build: &Path) -> bool {
        options.watch && WebCompiler::has_previous_build(last_build)
    }

    fn builds_before_serving(options: &DevServerOptions, serve_last_build: bool) -> bool {
        options.build && !serve_last_build
    }

    fn check_output_directory(output_directory: &Path) -> Result<(), Failure> {
        if std::fs::metadata(output_directory).is_ok_and(|metadata| metadata.is_dir()) {
            return Ok(());
        }
        Err(Failure::one(diagnostic(
            KwyckrCode::from_number(1304),
            format!(
                "Cannot serve missing bundle directory {}.",
                output_directory.display()
            ),
            Some(String::from(
                "Run `yckr --kw bundle` or remove --no-bundle.",
            )),
            None,
        )))
    }
}
