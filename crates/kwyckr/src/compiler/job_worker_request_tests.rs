#![allow(clippy::expect_used)]

use crate::{BuildOptions, WebCompiler};
use std::fs;

struct JobWorkerProject;

impl JobWorkerProject {
    const OUTPUT: &'static str = "dist/web";
    const WORKER: &'static str = "server/workers/mirror.py";
    const PAGE: [(&'static str, &'static str); 2] = [
        ("client/pages/view.html", "<app-view />"),
        (
            "client/components/app/view/view.html",
            "<main>Public page</main>",
        ),
    ];

    fn build(parameter: &str) -> Result<(), String> {
        let root = tempfile::tempdir().expect("project");
        let worker = Self::worker(parameter);
        let files = Self::PAGE
            .into_iter()
            .chain([(Self::WORKER, worker.as_str())]);
        for (relative, contents) in files {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, contents).expect("file");
        }
        let options = BuildOptions {
            output_directory: root.path().join(Self::OUTPUT),
            ..BuildOptions::default()
        };
        WebCompiler::build(root.path(), &options)
            .map(|_| ())
            .map_err(|failure| failure.to_string())
    }

    fn worker(parameter: &str) -> String {
        format!(
            "import urllib.request\n\n\n@job({{\"mostseconds\":60}})\nclass Handler:\n    @staticmethod\n    def POST({parameter}: urllib.request.Request):\n        return {{}}\n"
        )
    }
}

#[test]
fn a_build_refuses_a_job_worker_that_gives_the_request_another_name() {
    let refused = JobWorkerProject::build("incoming").expect_err("another name");
    assert!(refused.contains("YC1504"), "{refused}");
    assert!(
        refused.contains("under another name than `request`"),
        "{refused}"
    );
}

#[test]
fn a_build_accepts_a_job_worker_that_names_the_request() {
    JobWorkerProject::build("request").expect("the request has its name");
}
