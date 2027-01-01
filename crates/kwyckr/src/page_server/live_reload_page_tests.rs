use super::HotUpdateHub;
use serde_json::Value;
use yckr_core::node_driver::NodeDriver;

struct LiveReloadPage;

impl LiveReloadPage {
    const DRIVER: &'static str = include_str!("live_reload_page_driver.mjs");
    const DRIVER_FILE: &'static str = "driver.mjs";
    const CLIENT_FILE: &'static str = "live-reload.mjs";
    const OPENED: &'static str = "opened";
    const UPDATED: &'static str = "updated";
    const PLACE: &'static str = "at view.html:2:1";

    fn after(lists: [&str; 2]) -> Option<Value> {
        NodeDriver::available().then(|| Self::boxes(lists))
    }

    fn boxes(lists: [&str; 2]) -> Value {
        let folder = tempfile::tempdir().expect("page folder");
        let driver = folder.path().join(Self::DRIVER_FILE);
        std::fs::write(&driver, Self::DRIVER).expect("driver");
        std::fs::write(
            folder.path().join(Self::CLIENT_FILE),
            HotUpdateHub::LIVE_RELOAD_CLIENT,
        )
        .expect("page script");
        let mut command = NodeDriver::command();
        command.arg(driver).args(lists);
        let output = NodeDriver::output(&mut command).expect("node driver.mjs");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{errors}");
        assert!(errors.is_empty(), "{errors}");
        serde_json::from_slice(&output.stdout).expect("the text of the two boxes")
    }

    fn text<'boxes>(boxes: &'boxes Value, moment: &str) -> &'boxes str {
        boxes[moment].as_str().expect("the text of a box")
    }
}

#[test]
fn an_empty_problem_list_shows_no_box_for_a_problem_that_is_already_fixed() {
    let Some(boxes) = LiveReloadPage::after(["empty", "empty"]) else {
        return;
    };
    assert_eq!(LiveReloadPage::text(&boxes, LiveReloadPage::UPDATED), "");
}

#[test]
fn an_empty_problem_list_removes_the_box_that_the_page_shows() {
    let Some(boxes) = LiveReloadPage::after(["problem", "empty"]) else {
        return;
    };
    let opened = LiveReloadPage::text(&boxes, LiveReloadPage::OPENED);
    assert!(opened.contains(LiveReloadPage::PLACE), "{opened}");
    assert_eq!(LiveReloadPage::text(&boxes, LiveReloadPage::UPDATED), "");
}

#[test]
fn a_problem_list_that_cannot_be_read_shows_the_problems_of_the_event() {
    let Some(boxes) = LiveReloadPage::after(["empty", "unreadable"]) else {
        return;
    };
    let updated = LiveReloadPage::text(&boxes, LiveReloadPage::UPDATED);
    assert!(updated.contains(LiveReloadPage::PLACE), "{updated}");
}
