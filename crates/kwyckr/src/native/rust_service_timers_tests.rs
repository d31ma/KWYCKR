#![allow(clippy::expect_used)]

use super::native_application_tests::ApplicationLifetimeTests;
#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};

struct ServiceTimerTests;

impl ServiceTimerTests {
    const COLLECTOR: &'static str = r#"
#[Service]
#[Lifetime({"value":"application"})]
struct CollectorService { failing: std::sync::atomic::AtomicBool }
impl CollectorService {
    fn new() -> Self { Self { failing: std::sync::atomic::AtomicBool::new(true) } }

    #[Every("1s")]
    fn sample(&self) { Probe::record("sampled"); }

    #[Every("2m")]
    pub fn check(&self) -> Result<i64, String> {
        Probe::record("checked");
        if self.failing.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(String::from("private detail"));
        }
        Ok(1)
    }

    #[Every("1h")]
    pub fn explode(&self) { panic!("authored timer panic"); }

    #[Every("1s")]
    pub fn nested(&self) {
        let answer = native_service_timer_run(0);
        Probe::record(if answer == 1 { "skipped" } else { "overlapped" });
    }
}
"#;
    const CALLER: &'static str = r#"
fn main() {
    assert_eq!(native_service_timer_run(0), 2, "no timer runs before the application starts");
    assert!(tac_native_application_start());
    let intervals = [0, 1, 2, 3, 4].map(|index| native_service_timer_milliseconds(index));
    assert_eq!(intervals, [1_000, 120_000, 3_600_000, 1_000, 0]);
    let name = unsafe { core::ffi::CStr::from_ptr(native_service_timer_name(1)) };
    assert_eq!(name.to_str(), Ok("CollectorService.check"));
    assert!(native_service_timer_name(4).is_null());
    assert_eq!(native_service_timer_run(0), 0);
    assert_eq!(native_service_timer_run(0), 0);
    assert_eq!(Probe::count("sampled"), 2, "the method runs with no page open");
    assert_eq!(native_service_timer_run(1), 2, "a returned error is a failed run");
    assert_eq!(native_service_timer_run(1), 0, "the timer goes on after an error");
    assert_eq!(native_service_timer_run(2), 2, "a panic is a failed run");
    assert_eq!(native_service_timer_run(3), 0);
    assert_eq!(Probe::count("skipped"), 1);
    assert_eq!(Probe::count("sampled"), 2, "a run inside another run is skipped");
    assert_eq!(native_service_timer_run(4), 2);
    tac_native_application_shutdown();
    assert_eq!(native_service_timer_run(0), 2, "no timer runs after quit");
    assert_eq!(Probe::count("sampled"), 2);
}
"#;

    fn refusal(method: &str) -> String {
        let root = tempfile::tempdir().expect("fixture");
        let collector = format!(
            "#[Service]\n#[Lifetime({{\"value\":\"application\"}})]\n#[derive(Default)]\nstruct CollectorService {{}}\nimpl CollectorService {{\n    #[Every(\"1s\")]\n    {method}\n}}\n"
        );
        ApplicationLifetimeTests::stage(root.path(), &collector, None)
            .expect_err("an unsupported timer method")
            .to_string()
    }
}

#[tokio::test]
async fn an_application_service_timer_runs_without_a_page_and_never_overlaps() {
    let root = tempfile::tempdir().expect("fixture");
    let source = ApplicationLifetimeTests::stage(root.path(), ServiceTimerTests::COLLECTOR, None)
        .expect("stage");
    super::native_page_graph_tests::NativePageGraphCheck::execute(
        &source,
        &(ApplicationLifetimeTests::PROBE.to_owned() + ServiceTimerTests::CALLER),
    )
    .await;
}

#[test]
fn an_async_timer_method_on_an_application_service_stops_the_build() {
    let refusal = ServiceTimerTests::refusal("pub async fn sample(&self) {}");
    assert!(refusal.contains("KW1406"), "{refusal}");
    assert!(refusal.contains("CollectorService.sample"), "{refusal}");
    assert!(refusal.contains("is not async"), "{refusal}");
}

#[test]
fn a_timer_method_that_takes_mutable_self_stops_the_build() {
    let refusal = ServiceTimerTests::refusal("pub fn sample(&mut self) {}");
    assert!(refusal.contains("KW1406"), "{refusal}");
    assert!(refusal.contains("&mut self methods"), "{refusal}");
}

#[cfg(target_os = "macos")]
impl ServiceTimerTests {
    const COUNTER: &'static str = r#"
#[Service]
#[Lifetime({"value":"application"})]
#[derive(Default)]
struct CollectorService { runs: std::sync::atomic::AtomicI64, busy: std::sync::atomic::AtomicBool }
impl CollectorService {
    #[Every("1s")]
    fn sample(&self) {
        let order = std::sync::atomic::Ordering::SeqCst;
        assert!(!self.busy.swap(true, order));
        let run = self.runs.fetch_add(1, order) + 1;
        println!("run {run}");
        std::thread::sleep(std::time::Duration::from_millis([0, 1500][usize::from(run == 2)]));
        self.busy.store(false, order);
    }

    #[Every("1s")]
    fn fail(&self) -> Result<(), String> { Err(String::from("private detail")) }
}
"#;

    async fn compile(root: &Path) -> PathBuf {
        let source =
            ApplicationLifetimeTests::stage(root, Self::COUNTER, None).expect("staged service");
        let library = root.join("libservicetimercheck.a");
        super::rust::compile(&source, crate::linkage::Linkage::Static, None, &library)
            .await
            .expect("Rust library");
        let host = root.join("ServiceTimerCheck.swift");
        let timers = include_str!("MacOsServiceTimers.swift");
        let check = include_str!("NativeServiceTimerCheck.fixture.swift");
        std::fs::write(&host, format!("{check}\n{timers}")).expect("host");
        let executable = root.join("ServiceTimerCheck");
        let paths = [&host, &library, &executable].map(|path| path.to_str().expect("path"));
        super::host::run_tool(
            "/usr/bin/xcrun",
            &[
                "swiftc",
                "-parse-as-library",
                paths[0],
                paths[1],
                "-o",
                paths[2],
            ],
        )
        .await
        .expect("host with the generated timers");
        executable
    }
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_macos_host_timer_runs_again_and_again_with_no_window() {
    let root = tempfile::tempdir().expect("fixture");
    let executable = ServiceTimerTests::compile(root.path()).await;
    let output = super::host::run_tool(executable.to_str().expect("path"), &[])
        .await
        .expect("timer host");
    let runs = output
        .lines()
        .filter(|line| line.starts_with("run "))
        .count();
    assert!((3..=6).contains(&runs), "{output}");
    assert_eq!(
        output
            .matches("recorded timer.failed CollectorService.fail")
            .count(),
        1,
        "{output}"
    );
    assert!(!output.contains("private detail"), "{output}");
    assert!(output.contains("stopped\nno run after stop"), "{output}");
}
