#![allow(clippy::expect_used)]

use crate::{BuildOptions, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::{Path, PathBuf};

struct PrivateConfiguration;

impl PrivateConfiguration {
    const OUTPUT: &'static str = "dist/web";
    const ENV_FILE: &'static str = ".env";
    const CANARY: &'static str = "private-configuration-canary";
    const ENV_NAME: &'static str = "YON_BUILD_MUST_NOT_RESOLVE";
    const FILES: [(&'static str, &'static str); 6] = [
        ("client/pages/view.html", "<app-view />"),
        (
            "client/components/app/view/view.html",
            "<main>Public page</main>",
        ),
        (
            "client/manifest.json",
            r#"{"name":"Public","tac":{"label":"Public"}}"#,
        ),
        (
            "server/application.json",
            r#"{"datasource":{"url":"postgres://owned.invalid/catalog"}}"#,
        ),
        (
            Self::ENV_FILE,
            "YON_BUILD_MUST_NOT_RESOLVE=private-configuration-canary",
        ),
        (
            "server/application.production.json",
            r#"{"redis":{"password":"private-configuration-canary"}}"#,
        ),
    ];

    fn project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, contents) in Self::FILES {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, contents).expect("file");
        }
        root
    }

    fn options(root: &Path) -> BuildOptions {
        BuildOptions {
            output_directory: root.join(Self::OUTPUT),
            ..BuildOptions::default()
        }
    }

    fn output_files(directory: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in fs::read_dir(directory).expect("output folder") {
            let path = entry.expect("entry").path();
            Self::add_file_or_folder(path, &mut files);
        }
        files
    }

    fn add_file_or_folder(path: PathBuf, files: &mut Vec<PathBuf>) {
        if path.is_dir() {
            files.extend(Self::output_files(&path));
            return;
        }
        files.push(path);
    }

    fn private_files(directory: &Path) -> Vec<PathBuf> {
        Self::output_files(directory)
            .into_iter()
            .filter(|path| Self::is_private(path))
            .collect()
    }

    fn is_private(path: &Path) -> bool {
        let bytes = fs::read(path).expect("artifact");
        let text = String::from_utf8_lossy(&bytes);
        let named_env = path.file_name() == Some(std::ffi::OsStr::new(Self::ENV_FILE));
        named_env || text.contains(Self::CANARY) || text.contains(Self::ENV_NAME)
    }
}

#[test]
fn tac_build_does_not_resolve_or_publish_server_configuration() {
    let root = PrivateConfiguration::project();
    let project =
        ProjectDiscovery::discover(root.path()).expect("discovery ignores runtime secrets");
    let options = PrivateConfiguration::options(root.path());
    let output = WebCompiler::build_project(&project, &options)
        .expect("Tac build never resolves server configuration");
    assert_eq!(output.route_count(), 1);
    let private = PrivateConfiguration::private_files(output.output_directory());
    assert!(private.is_empty(), "{private:?}");
}
