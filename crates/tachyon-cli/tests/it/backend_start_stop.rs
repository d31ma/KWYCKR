use std::error::Error;
use std::io::{Read as _, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

struct StopProject {
    root: tempfile::TempDir,
    tools: tempfile::TempDir,
}

struct Ended {
    status: ExitStatus,
    took: Duration,
    stdout: String,
    stderr: String,
}

impl StopProject {
    const SECRET: &'static str = "backend-start-stop-secret-41c9";
    const STOP_LINE: &'static str = "tachyon-backend-stopped";
    const FAILED_LINE: &'static str = "tachyon-backend-failed";
    const CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const PROBE_WAIT: Duration = Duration::from_mins(1);
    const SLOW_COMMAND: &'static str = "sleep 30";
    const HANGING_PROBE: &'static str = "setTimeout(() => {}, 60000)";
    const LATE_WAIT: &'static str = "sleep 2";
    const TYPESCRIPT_SERVICE: &'static str = "@Service\nexport default class SlowService {\n  @OnStart\n  initialize(): void {\n    console.log('started')\n  }\n}\n";
    const STARTUP_BOUND: Duration = Duration::from_mins(1);
    const SLOW_TOOL: &'static str = "#!/bin/sh\ncase \"$1\" in version) echo 'go version go1.99.0 darwin/arm64'; exit 0;; esac\nexec sleep 30\n";
    const GO_CONTROLLER: &'static str = "// @RequestRoute(\"/stock\")\n// @Public\ntype StockController struct {\n}\n\n// @GetRoute\nfunc (controller *StockController) GetStock() any {\n\treturn []int{1, 2}\n}\n";
    const SLOW_CHECK: &'static str = "#!/bin/sh\nexec sleep 30\n";
    const CUT_BOUND: Duration = Duration::from_secs(13);
    const BIND_STOP_BOUND: Duration = Duration::from_secs(16);

    fn create(slow: bool) -> Result<Self, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/controllers/ItemsController.js", Self::CONTROLLER),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("parent folder")?)?;
            std::fs::write(path, text)?;
        }
        let tools = tempfile::tempdir()?;
        let project = Self { root, tools };
        project.write_node()?;
        project.set_slow(slow)?;
        Ok(project)
    }

    fn create_with_typescript() -> Result<Self, Box<dyn Error>> {
        let project = Self::create(false)?;
        let service = project.root.path().join("client/services/SlowService.ts");
        std::fs::create_dir_all(service.parent().ok_or("services folder")?)?;
        let marker = project.root.path().display().to_string();
        let text = format!(
            "@Service\nexport default class SlowService {{\n  @OnStart\n  initialize(): void {{\n    console.log('{marker}')\n  }}\n}}\n"
        );
        std::fs::write(service, text)?;
        let tsc = project.tools.path().join("tsc");
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in --version) echo 'Version 6.0.2'; exit 0;; esac\nexec '{}' -e 'setTimeout(() => {{}}, 60000)'\n",
            Self::real_node()?
        );
        std::fs::write(&tsc, script)?;
        std::fs::set_permissions(&tsc, std::fs::Permissions::from_mode(0o755))?;
        Ok(project)
    }

    fn slow_tool_of(parent: u32, backend: Option<u32>) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut found = Self::tools_of(parent, backend)?;
        while found.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            found = Self::tools_of(parent, backend)?;
        }
        Ok(found.first().copied().ok_or("no slow tsc process")?)
    }

    fn tools_of(parent: u32, backend: Option<u32>) -> Result<Vec<u32>, Box<dyn Error>> {
        Ok(Self::children_of(parent)?
            .into_iter()
            .filter(|pid| Some(*pid) != backend)
            .collect())
    }

    fn create_with_slow_tool(
        name: &str,
        body: &str,
        extra: &[(&str, &str)],
    ) -> Result<Self, Box<dyn Error>> {
        let project = Self::create(false)?;
        for (relative, text) in extra {
            let path = project.root.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("parent folder")?)?;
            std::fs::write(path, text)?;
        }
        let tool = project.tools.path().join(name);
        std::fs::write(&tool, body)?;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755))?;
        Ok(project)
    }

    fn create_with_slow_go() -> Result<Self, Box<dyn Error>> {
        Self::create_with_slow_tool(
            "go",
            Self::SLOW_TOOL,
            &[("server/controllers/StockController.go", Self::GO_CONTROLLER)],
        )
    }

    fn create_with_slow_byckr() -> Result<Self, Box<dyn Error>> {
        let project = Self::create_with_slow_tool("byckr", Self::SLOW_CHECK, &[])?;
        let store = project.tools.path().join("fylo-root");
        std::fs::create_dir_all(&store)?;
        let settings = format!(
            "{{\"datasource\": {{\"driver\": \"byckr\", \"url\": \"{}\"}}}}",
            std::fs::canonicalize(&store)?.display()
        );
        std::fs::write(
            project.root.path().join("server/application.json"),
            settings,
        )?;
        Ok(project)
    }

    fn slow_child_of(parent: u32) -> Result<u32, Box<dyn Error>> {
        Self::child_running(parent, Self::SLOW_COMMAND)
    }

    fn probe_of(parent: u32) -> Result<u32, Box<dyn Error>> {
        Self::child_running(parent, Self::HANGING_PROBE)
    }

    fn child_running(parent: u32, text: &str) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut found = Self::children_running(parent, text)?;
        while found.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            found = Self::children_running(parent, text)?;
        }
        Ok(found.first().copied().ok_or("no slow tool process")?)
    }

    fn children_running(parent: u32, text: &str) -> Result<Vec<u32>, Box<dyn Error>> {
        let listing = Command::new("ps")
            .args(["-A", "-ww", "-o", "pid=,ppid=,command="])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter(|line| line.contains(text))
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let process: u32 = fields.next()?.parse().ok()?;
                let owner: u32 = fields.next()?.parse().ok()?;
                (owner == parent).then_some(process)
            })
            .collect())
    }

    fn create_failing() -> Result<Self, Box<dyn Error>> {
        let project = Self::create(false)?;
        let node = project.tools.path().join("node");
        std::fs::write(&node, "#!/bin/sh\nexit 1\n")?;
        Ok(project)
    }

    fn real_node() -> Result<String, Box<dyn Error>> {
        Self::real_tool("node")
    }

    fn real_tool(name: &str) -> Result<String, Box<dyn Error>> {
        let found = Command::new("sh")
            .args(["-c", &format!("command -v {name}")])
            .output()?;
        let path = String::from_utf8(found.stdout)?.trim().to_owned();
        assert!(!path.is_empty(), "{name} must be on PATH for this test");
        Ok(path)
    }

    fn create_with_late_tool(name: &str, extra: &[(&str, &str)]) -> Result<Self, Box<dyn Error>> {
        let real = Self::real_tool(name)?;
        let script = format!(
            "#!/bin/sh\n{wait}\nexec '{real}' \"$@\"\n",
            wait = Self::LATE_WAIT
        );
        Self::create_with_slow_tool(name, &script, extra)
    }

    fn tools_text(&self) -> String {
        self.tools.path().display().to_string()
    }

    fn command_with(&self, arguments: &[&str]) -> Result<Child, Box<dyn Error>> {
        let mut command = self.ty()?;
        command
            .args(arguments)
            .arg(self.root.path())
            .current_dir(self.root.path())
            .stdin(Stdio::null());
        Ok(command.spawn()?)
    }

    fn bundled(&self) -> Result<(), Box<dyn Error>> {
        let ended = Self::ended(self.command_with(&["bundle"])?, Self::STARTUP_BOUND)?;
        assert!(ended.status.success(), "{}", ended.stderr);
        Ok(())
    }

    fn stop_during_startup(&self, arguments: &[&str], command: &str) -> Result<(), Box<dyn Error>> {
        let child = self.command_with(arguments)?;
        let found = Self::child_running(child.id(), &self.tools_text());
        Self::send("TERM", child.id())?;
        let ended = Self::ended(child, Self::STARTUP_BOUND)?;
        let tool = found?;
        assert!(
            ended.status.success(),
            "{:?} {}",
            ended.status,
            ended.stderr
        );
        assert!(
            ended
                .stderr
                .contains("\"event\":\"runtime.shutdown_requested\""),
            "{}",
            ended.stderr
        );
        assert!(
            ended.stderr.contains(&format!("\"command\":\"{command}\"")),
            "{}",
            ended.stderr
        );
        Self::gone_within(&[tool], Duration::from_secs(1))?;
        assert_eq!(
            Self::running_with(&self.root.path().display().to_string())?,
            Vec::<String>::new()
        );
        Ok(())
    }

    fn running_with(text: &str) -> Result<Vec<String>, Box<dyn Error>> {
        let listing = Command::new("ps")
            .args(["-A", "-ww", "-o", "pid=,command="])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter(|line| line.contains(text))
            .map(str::to_owned)
            .collect())
    }

    fn flag(&self) -> PathBuf {
        self.tools.path().join("slow")
    }

    fn write_node(&self) -> Result<(), Box<dyn Error>> {
        let node = self.tools.path().join("node");
        let real = Self::real_node()?;
        let script = format!(
            "#!/bin/sh\nif [ -f '{flag}' ]; then exec '{real}' -e '{probe}'; fi\nexec '{real}' \"$@\"\n",
            flag = self.flag().display(),
            probe = Self::HANGING_PROBE
        );
        std::fs::write(&node, script)?;
        std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755))?;
        Ok(())
    }

    fn set_slow(&self, slow: bool) -> Result<(), Box<dyn Error>> {
        if slow {
            std::fs::write(self.flag(), "slow")?;
        }
        if !slow && self.flag().exists() {
            std::fs::remove_file(self.flag())?;
        }
        Ok(())
    }

    fn path_value(&self) -> Result<String, Box<dyn Error>> {
        let inherited = std::env::var("PATH")?;
        Ok(format!("{}:{inherited}", self.tools.path().display()))
    }

    fn ty(&self) -> Result<Command, Box<dyn Error>> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command
            .env("PATH", self.path_value()?)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        Ok(command)
    }

    fn backend(&self) -> Result<(Child, ChildStdin), Box<dyn Error>> {
        let mut command = self.ty()?;
        command
            .args(["serve", "--backend"])
            .arg(self.root.path())
            .stdin(Stdio::piped());
        let mut child = command.spawn()?;
        let mut input = child.stdin.take().ok_or("stdin")?;
        writeln!(input, "{}", Self::SECRET)?;
        Ok((child, input))
    }

    fn serve(&self, watch: bool) -> Result<Child, Box<dyn Error>> {
        let mut command = self.ty()?;
        command.arg("serve");
        if !watch {
            command.arg("--no-watch");
        }
        command
            .args(["--port", "0"])
            .arg(self.root.path())
            .stdin(Stdio::null());
        Ok(command.spawn()?)
    }

    fn table() -> Result<Vec<(u32, u32)>, Box<dyn Error>> {
        let listing = Command::new("ps")
            .args(["-A", "-o", "pid=,ppid="])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                Some((fields.next()?.parse().ok()?, fields.next()?.parse().ok()?))
            })
            .collect())
    }

    fn children_of(parent: u32) -> Result<Vec<u32>, Box<dyn Error>> {
        Ok(Self::table()?
            .into_iter()
            .filter(|(_, ppid)| *ppid == parent)
            .map(|(pid, _)| pid)
            .collect())
    }

    fn first_child(parent: u32) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut children = Self::children_of(parent)?;
        while children.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            children = Self::children_of(parent)?;
        }
        assert_eq!(
            children.len(),
            1,
            "one child of {parent} expected: {children:?}"
        );
        Ok(children.first().copied().ok_or("no child")?)
    }

    fn send(signal: &str, pid: u32) -> Result<(), Box<dyn Error>> {
        let sent = Command::new("/bin/kill")
            .args([format!("-{signal}"), pid.to_string()])
            .status()?;
        assert!(sent.success(), "kill -{signal} {pid}");
        Ok(())
    }

    fn ended(mut child: Child, limit: Duration) -> Result<Ended, Box<dyn Error>> {
        let started = Instant::now();
        let mut status = child.try_wait()?;
        while status.is_none() && started.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(50));
            status = child.try_wait()?;
        }
        let took = started.elapsed();
        let Some(status) = status else {
            Self::send("KILL", child.id())?;
            let _reaped = child.wait()?;
            return Err(format!("ty did not exit within {limit:?}").into());
        };
        let mut stdout = String::new();
        let mut stderr = String::new();
        if let Some(mut pipe) = child.stdout.take() {
            pipe.read_to_string(&mut stdout)?;
        }
        if let Some(mut pipe) = child.stderr.take() {
            pipe.read_to_string(&mut stderr)?;
        }
        Ok(Ended {
            status,
            took,
            stdout,
            stderr,
        })
    }

    fn alive(pids: &[u32]) -> Result<Vec<u32>, Box<dyn Error>> {
        let running: Vec<u32> = Self::table()?.into_iter().map(|(pid, _)| pid).collect();
        Ok(pids
            .iter()
            .copied()
            .filter(|pid| running.contains(pid))
            .collect())
    }

    fn gone_within(pids: &[u32], limit: Duration) -> Result<(), Box<dyn Error>> {
        let deadline = Instant::now() + limit;
        while !Self::alive(pids)?.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(
            Self::alive(pids)?,
            Vec::<u32>::new(),
            "left after {limit:?}"
        );
        std::thread::sleep(Duration::from_secs(5));
        assert_eq!(Self::alive(pids)?, Vec::<u32>::new(), "left 5 s later");
        Ok(())
    }

    fn assert_stopped(ended: &Ended) {
        assert_eq!(
            ended.status.code(),
            Some(0),
            "{}{}",
            ended.stdout,
            ended.stderr
        );
        assert_eq!(ended.stdout.trim(), Self::STOP_LINE, "{}", ended.stderr);
        assert!(
            !ended.stdout.contains(Self::FAILED_LINE),
            "{}",
            ended.stdout
        );
    }

    fn assert_quiet_stop(ended: &Ended) {
        assert_eq!(
            ended.status.code(),
            Some(0),
            "{}{}",
            ended.stdout,
            ended.stderr
        );
        let all = format!("{}{}", ended.stdout, ended.stderr);
        assert!(!all.contains("KW2116"), "{all}");
        assert!(!all.contains("stopped before it was ready"), "{all}");
        assert!(!all.contains(Self::STOP_LINE), "{all}");
    }
}

#[test]
fn a_stop_during_bind_cuts_it_after_ten_seconds_and_ends_the_probe() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let (backend, _input) = project.backend()?;
    let probe = StopProject::probe_of(backend.id())?;
    StopProject::send("INT", backend.id())?;
    let ended = StopProject::ended(backend, StopProject::BIND_STOP_BOUND)?;
    StopProject::assert_stopped(&ended);
    assert!(ended.took >= Duration::from_secs(9), "{:?}", ended.took);
    StopProject::gone_within(&[probe], Duration::from_secs(1))
}

#[test]
fn a_probe_ended_by_sigint_reads_as_a_stop() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let (backend, _input) = project.backend()?;
    let probe = StopProject::probe_of(backend.id())?;
    StopProject::send("INT", probe)?;
    let ended = StopProject::ended(backend, Duration::from_secs(8))?;
    StopProject::assert_stopped(&ended);
    StopProject::gone_within(&[probe], Duration::from_secs(1))
}

#[test]
fn a_probe_that_fails_still_refuses_the_start() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create_failing()?;
    let (backend, _input) = project.backend()?;
    let ended = StopProject::ended(backend, StopProject::PROBE_WAIT)?;
    assert_eq!(
        ended.status.code(),
        Some(1),
        "{}{}",
        ended.stdout,
        ended.stderr
    );
    assert!(
        ended.stdout.contains(StopProject::FAILED_LINE),
        "{}",
        ended.stdout
    );
    assert!(ended.stdout.contains("KY2101"), "{}", ended.stdout);
    assert!(
        !ended.stdout.contains(StopProject::STOP_LINE),
        "{}",
        ended.stdout
    );
    Ok(())
}

#[test]
fn closed_input_during_bind_stops_the_backend_within_its_bound() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let (backend, input) = project.backend()?;
    let probe = StopProject::probe_of(backend.id())?;
    drop(input);
    let ended = StopProject::ended(backend, StopProject::BIND_STOP_BOUND)?;
    StopProject::assert_stopped(&ended);
    StopProject::gone_within(&[probe], Duration::from_secs(1))
}

#[test]
fn a_second_signal_during_bind_exits_at_once_with_the_forced_code() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let (backend, _input) = project.backend()?;
    let probe = StopProject::probe_of(backend.id())?;
    StopProject::send("INT", backend.id())?;
    std::thread::sleep(Duration::from_millis(300));
    StopProject::send("INT", backend.id())?;
    let ended = StopProject::ended(backend, Duration::from_secs(5))?;
    assert_eq!(
        ended.status.code(),
        Some(130),
        "{}{}",
        ended.stdout,
        ended.stderr
    );
    StopProject::gone_within(&[probe], Duration::from_secs(1))
}

fn stop_during_start(watch: bool) -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let server = project.serve(watch)?;
    let backend = StopProject::first_child(server.id())?;
    let probe = StopProject::probe_of(backend)?;
    StopProject::send("INT", server.id())?;
    let ended = StopProject::ended(server, Duration::from_secs(40))?;
    StopProject::assert_quiet_stop(&ended);
    StopProject::gone_within(&[backend, probe], Duration::from_secs(1))
}

#[test]
fn a_stop_during_the_backend_start_ends_ty_serve_quietly() -> Result<(), Box<dyn Error>> {
    stop_during_start(true)
}

#[test]
fn a_stop_during_the_backend_start_ends_ty_serve_no_watch_quietly() -> Result<(), Box<dyn Error>> {
    stop_during_start(false)
}

#[test]
fn a_forced_exit_of_ty_serve_during_bind_leaves_no_backend_behind() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create(true)?;
    let server = project.serve(false)?;
    let backend = StopProject::first_child(server.id())?;
    let probe = StopProject::probe_of(backend)?;
    StopProject::send("INT", server.id())?;
    std::thread::sleep(Duration::from_millis(300));
    StopProject::send("INT", server.id())?;
    let ended = StopProject::ended(server, Duration::from_secs(5))?;
    assert_eq!(
        ended.status.code(),
        Some(130),
        "{}{}",
        ended.stdout,
        ended.stderr
    );
    StopProject::gone_within(&[backend, probe], StopProject::BIND_STOP_BOUND)
}

#[test]
fn a_stop_during_a_backend_restart_ends_ty_serve_and_the_new_backend() -> Result<(), Box<dyn Error>>
{
    let project = StopProject::create(false)?;
    let mut server = project.serve(false)?;
    StopProject::wait_ready(&mut server)?;
    let backend = StopProject::first_child(server.id())?;
    project.set_slow(true)?;
    StopProject::send("KILL", backend)?;
    let restarted = StopProject::wait_for_new_child(server.id(), backend)?;
    let probe = StopProject::probe_of(restarted)?;
    StopProject::send("INT", server.id())?;
    let ended = StopProject::ended(server, Duration::from_secs(40))?;
    assert_eq!(ended.status.code(), Some(0), "{}", ended.stderr);
    StopProject::gone_within(&[restarted, probe], Duration::from_secs(1))
}

impl StopProject {
    fn wait_ready(server: &mut Child) -> Result<(), Box<dyn Error>> {
        let stdout = server.stdout.take().ok_or("stdout")?;
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead as _;
            for line in std::io::BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
            {
                let _sent = sender.send(line);
            }
        });
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut ready = false;
        while !ready && Instant::now() < deadline {
            let line = receiver
                .recv_timeout(Duration::from_secs(1))
                .unwrap_or_default();
            ready = line.contains(" ready at http://");
        }
        assert!(ready, "ty serve never said it was ready");
        Ok(())
    }

    fn wait_for_new_child(parent: u32, old: u32) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut found = Self::children_of(parent)?;
        while !found.iter().any(|pid| *pid != old) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            found = Self::children_of(parent)?;
        }
        Ok(found
            .into_iter()
            .find(|pid| *pid != old)
            .ok_or("no restarted backend")?)
    }
}

#[test]
fn a_stop_during_the_site_build_ends_ty_serve_quietly_and_ends_tsc() -> Result<(), Box<dyn Error>> {
    let project = StopProject::create_with_typescript()?;
    let server = project.serve(false)?;
    let backend = StopProject::first_child(server.id())?;
    let tsc = StopProject::slow_tool_of(server.id(), Some(backend))?;
    std::thread::sleep(Duration::from_secs(3));
    StopProject::send("INT", server.id())?;
    let ended = StopProject::ended(server, Duration::from_secs(40))?;
    StopProject::assert_quiet_stop(&ended);
    StopProject::gone_within(&[backend, tsc], Duration::from_secs(1))
}

#[test]
fn a_stop_during_a_slow_handler_compile_ends_the_backend_at_the_cut() -> Result<(), Box<dyn Error>>
{
    let project = StopProject::create_with_slow_go()?;
    let (backend, _input) = project.backend()?;
    let compiler = StopProject::slow_child_of(backend.id())?;
    StopProject::send("INT", backend.id())?;
    let ended = StopProject::ended(backend, StopProject::CUT_BOUND)?;
    StopProject::assert_stopped(&ended);
    assert!(ended.took < StopProject::CUT_BOUND, "{:?}", ended.took);
    StopProject::gone_within(&[compiler], Duration::from_secs(1))
}

#[test]
fn a_stop_while_the_storage_program_check_hangs_ends_the_backend_at_the_cut()
-> Result<(), Box<dyn Error>> {
    let project = StopProject::create_with_slow_byckr()?;
    let (backend, _input) = project.backend()?;
    let check = StopProject::slow_child_of(backend.id())?;
    StopProject::send("INT", backend.id())?;
    let ended = StopProject::ended(backend, StopProject::CUT_BOUND)?;
    StopProject::assert_stopped(&ended);
    StopProject::gone_within(&[check], Duration::from_secs(1))
}

#[test]
fn a_stop_during_the_first_bundle_watch_build_ends_it_after_the_build() -> Result<(), Box<dyn Error>>
{
    let project = StopProject::create_with_late_tool(
        "tsc",
        &[(
            "client/services/SlowService.ts",
            StopProject::TYPESCRIPT_SERVICE,
        )],
    )?;
    project.stop_during_startup(&["bundle", "--watch"], "bundle.watch")
}

#[test]
fn a_stop_during_the_first_static_preview_build_ends_it_after_the_build()
-> Result<(), Box<dyn Error>> {
    let project = StopProject::create_with_late_tool(
        "tsc",
        &[(
            "client/services/SlowService.ts",
            StopProject::TYPESCRIPT_SERVICE,
        )],
    )?;
    project.stop_during_startup(
        &[
            "preview",
            "--static",
            "--watch",
            "--host",
            "127.0.0.1",
            "--port",
            "0",
        ],
        "preview",
    )
}

#[test]
fn a_stop_during_the_start_handler_compile_ends_ty_start_after_its_start_up()
-> Result<(), Box<dyn Error>> {
    let project = StopProject::create_with_late_tool(
        "go",
        &[(
            "server/controllers/StockController.go",
            StopProject::GO_CONTROLLER,
        )],
    )?;
    project.bundled()?;
    project.stop_during_startup(&["start", "--host", "127.0.0.1", "--port", "0"], "start")
}
