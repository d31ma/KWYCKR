#![allow(clippy::expect_used)]

use super::native_timer_note::NativeTimerNote;
use super::registry::NativeCompanionInput;
use std::fs;
use yckr_contracts::NativeTarget;
use yckr_core::native_companion::NativeCompanion;

struct TimerNoteTests;

impl TimerNoteTests {
    const TIMED: &'static str = "#[Service]\nstruct TickerService { seconds: i64 }\nimpl TickerService {\n    #[Every(\"1s\")]\n    pub fn count(&mut self) { self.seconds += 1; }\n}\n";
    const PLAIN: &'static str = "#[Service]\nstruct TickerService { seconds: i64 }\nimpl TickerService {\n    pub fn count(&mut self) { self.seconds += 1; }\n}\n";

    fn page(source: &str, web_assembly: bool) -> Option<String> {
        Self::note(source, (web_assembly, false), NativeTarget::Macos)
    }

    fn application(target: NativeTarget) -> Option<String> {
        Self::note(Self::TIMED, (false, true), target)
    }

    fn note(
        source: &str,
        (web_assembly, application_provider): (bool, bool),
        target: NativeTarget,
    ) -> Option<String> {
        let root = tempfile::tempdir().expect("project");
        let path = root.path().join("TickerService.rs");
        fs::write(&path, source).expect("service");
        let input = NativeCompanionInput {
            snapshot_root: root.path().to_path_buf(),
            language: NativeCompanion::Rust,
            source: path,
            service: String::from("ticker"),
            class: String::from("TickerService"),
            web_assembly,
            application_provider,
        };
        NativeTimerNote::note(&[input], target).expect("note")
    }
}

#[test]
fn a_timer_in_a_linked_service_gets_a_note_that_names_the_method() {
    let note = TimerNoteTests::page(TimerNoteTests::TIMED, false).expect("a note");
    assert!(note.starts_with("Note: "), "{note}");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("does not run"), "{note}");
}

#[test]
fn a_linked_service_without_a_timer_gets_no_note() {
    assert_eq!(TimerNoteTests::page(TimerNoteTests::PLAIN, false), None);
}

#[test]
fn a_timer_in_a_service_that_runs_in_the_page_gets_no_note() {
    assert_eq!(TimerNoteTests::page(TimerNoteTests::TIMED, true), None);
}

#[test]
fn a_timer_in_an_application_service_runs_on_macos_and_gets_no_note() {
    assert_eq!(TimerNoteTests::application(NativeTarget::Macos), None);
}

#[test]
fn a_timer_in_an_application_service_gets_a_note_on_windows() {
    let note = TimerNoteTests::application(NativeTarget::Windows).expect("a note");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("page service"), "{note}");
}

#[test]
fn a_timer_in_an_application_service_gets_a_note_on_linux() {
    let note = TimerNoteTests::application(NativeTarget::Linux).expect("a note");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("page service"), "{note}");
}

#[test]
fn a_timer_in_an_application_service_gets_a_note_on_ios() {
    let note = TimerNoteTests::application(NativeTarget::Ios).expect("a note");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("page service"), "{note}");
}

#[test]
fn a_timer_in_an_application_service_gets_a_note_on_android() {
    let note = TimerNoteTests::application(NativeTarget::Android).expect("a note");
    assert!(note.contains("TickerService.count"), "{note}");
    assert!(note.contains("page service"), "{note}");
}
