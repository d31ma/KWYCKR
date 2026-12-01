use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};

struct StaticPreviewCli;

impl StaticPreviewCli {
    const READY: &'static str = "Tachyon preview ready at ";
    const PUBLISHED: &'static str = "Published bundle for kwyckr";
}

#[test]
fn kwyckr_preview_static_serves_the_existing_bundle() -> TestResult {
    let project = FrontendProject::new()?;
    project.write(
        "dist/web/index.html",
        &format!(
            "<!doctype html><html lang=\"en\"><body>{}</body></html>",
            StaticPreviewCli::PUBLISHED
        ),
    )?;
    let mut preview =
        RunningProcess::start(project.kwyckr("preview", &["--static", "--port", "0"])?)?;
    let line = preview.ready(StaticPreviewCli::READY)?;
    let address = HttpAnswer::address_after(&line, StaticPreviewCli::READY)?;
    let page = HttpAnswer::get(&address, "/", "text/html")?;
    let status = preview.stop()?;
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(
        page.body.contains(StaticPreviewCli::PUBLISHED),
        "{}",
        page.body
    );
    assert!(status.success(), "{status}");
    Ok(())
}
