#![allow(clippy::expect_used)]

use super::native_timer_note::NativeTimerNote;
use super::registry::NativeCompanionInput;
use std::fs;
use yckr_core::native_companion::NativeCompanion;

struct TimerNoteTests;

impl TimerNoteTests {
    const TIMED: &'static str = "#[Service]\nstruct TickerService { seconds: i64 }\nimpl TickerService {\n    #[Every(\"1s\")]\n    pub fn count(&mut self) { self.seconds += 1; }\n}\n";
    const PLAIN: &'static str = "#[Service]\nstruct TickerService { seconds: i64 }\nimpl TickerService {\n    pub fn count(&mut self) { self.seconds += 1; }\n}\n";

    fn note(source: &str, web_assembly: bool) -> Option<String> {
        let root = tempfile::tempdir().expect("project");
        let path = root.path().join("TickerService.rs");
        fs::write(&path, source).expect("service");
        NativeTimerNote::note(&[NativeCompanionInput {
            snapshot_root: root.path().to_path_buf(),
            language: NativeCompanion::Rust,
            source: path,
            service: String::from("ticker"),
            class: String::from("TickerService"),
            web_assembly,
            application_provider: false,
        }])
        .expect("note")
    }
}

#[test]
fn a_timer_in_a_linked_service_gets_a_note_that_names_the_method() {
    let note = TimerNoteTests::note(TimerNoteTests::TIMED, false).expect("a note");
    assert!(note.starts_with("Note: "), "{note}");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("does not run"), "{note}");
}

#[test]
fn a_linked_service_without_a_timer_gets_no_note() {
    assert_eq!(TimerNoteTests::note(TimerNoteTests::PLAIN, false), None);
}

#[test]
fn a_timer_in_a_service_that_runs_in_the_page_gets_no_note() {
    assert_eq!(TimerNoteTests::note(TimerNoteTests::TIMED, true), None);
}
