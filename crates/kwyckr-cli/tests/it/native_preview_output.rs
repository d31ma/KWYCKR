use crate::frontend_support::{FrontendProject, TestResult};
use std::error::Error;
use std::fs::File;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

struct WindowlessPreview {
    _project: FrontendProject,
    folder: tempfile::TempDir,
    child: Child,
}

impl WindowlessPreview {
    const TOOL_FOLDER: &'static str = "usr/bin";
    const TOOL: &'static str = "xcrun";
    const TOOL_MODE: u32 = 0o755;
    const DEVELOPER_FOLDER: &'static str = "DEVELOPER_DIR";
    const COMPILER: &'static str = "#!/bin/sh\ncase \"$*\" in *--version*) echo 'Swift version 6.0'; exit 0;; esac\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = -o ]; then output=\"$2\"; fi\n  shift\ndone\nprintf '#!/bin/sh\\nexit 0\\n' > \"$output\"\nchmod 755 \"$output\"\n";
    const MANIFEST: &'static str = r#"{"name":"Keeper Check"}"#;
    const STANDARD_OUTPUT: &'static str = "stdout.log";
    const STANDARD_ERROR: &'static str = "stderr.log";
    const OPENED: &'static str = "Opened the macos app against http://";
    const CLOSED: &'static str = "The macos app closed. yckr --kw preview keeps serving; save a source file to start it again.";
    const WAIT: Duration = Duration::from_mins(3);
    const LATER_CHECKS: Duration = Duration::from_secs(3);
    const STEP: Duration = Duration::from_millis(100);

    fn start() -> Result<Self, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        project.write("client/manifest.json", Self::MANIFEST)?;
        let folder = tempfile::tempdir()?;
        Self::write_compiler(&folder)?;
        let port = Self::free_port()?;
        let mut command = project.kwyckr(
            "preview",
            &[
                "--target",
                "macos",
                "--port",
                &port,
                "--no-self-restart",
                "--allow-untested",
            ],
        )?;
        let child = command
            .env(Self::DEVELOPER_FOLDER, folder.path())
            .stdout(File::create(folder.path().join(Self::STANDARD_OUTPUT))?)
            .stderr(File::create(folder.path().join(Self::STANDARD_ERROR))?)
            .spawn()?;
        Ok(Self {
            _project: project,
            folder,
            child,
        })
    }

    fn write_compiler(folder: &tempfile::TempDir) -> TestResult {
        let tools = folder.path().join(Self::TOOL_FOLDER);
        std::fs::create_dir_all(&tools)?;
        let tool = tools.join(Self::TOOL);
        std::fs::write(&tool, Self::COMPILER)?;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(Self::TOOL_MODE))?;
        Ok(())
    }

    fn free_port() -> Result<String, Box<dyn Error>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        Ok(listener.local_addr()?.port().to_string())
    }

    fn text(&self, stream: &str) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(self.folder.path().join(stream))?)
    }

    fn both_streams(&self) -> Result<String, Box<dyn Error>> {
        Ok(self.text(Self::STANDARD_OUTPUT)? + &self.text(Self::STANDARD_ERROR)?)
    }

    fn wait_until_closed(&self) -> TestResult {
        let deadline = Instant::now() + Self::WAIT;
        while !self.both_streams()?.contains(Self::CLOSED) {
            if Instant::now() >= deadline {
                return Err(format!("no closed line: {}", self.both_streams()?).into());
            }
            std::thread::sleep(Self::STEP);
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<ExitStatus, Box<dyn Error>> {
        Command::new("/bin/kill")
            .args(["-TERM", &self.child.id().to_string()])
            .stdin(Stdio::null())
            .status()?;
        Ok(self.child.wait()?)
    }

    fn lines_with(text: &str, wanted: &str) -> usize {
        text.lines().filter(|line| line.contains(wanted)).count()
    }
}

impl Drop for WindowlessPreview {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

#[test]
fn a_closed_native_app_is_reported_once_and_on_standard_output() -> TestResult {
    let mut preview = WindowlessPreview::start()?;
    preview.wait_until_closed()?;
    std::thread::sleep(WindowlessPreview::LATER_CHECKS);
    let status = preview.stop()?;
    let output = preview.text(WindowlessPreview::STANDARD_OUTPUT)?;
    let errors = preview.text(WindowlessPreview::STANDARD_ERROR)?;
    let seen = [
        WindowlessPreview::lines_with(&output, WindowlessPreview::OPENED),
        WindowlessPreview::lines_with(&output, WindowlessPreview::CLOSED),
        WindowlessPreview::lines_with(&errors, WindowlessPreview::OPENED),
        WindowlessPreview::lines_with(&errors, WindowlessPreview::CLOSED),
    ];
    assert_eq!(seen, [1, 1, 0, 0], "stdout: {output}\nstderr: {errors}");
    assert!(status.success(), "{status:?} {errors}");
    Ok(())
}
