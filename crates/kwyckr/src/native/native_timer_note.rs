use super::registry::NativeCompanionInput;
use crate::Failure;
use crate::tac_web::ServiceTimers;
use yckr_contracts::NativeTarget;

pub(super) struct NativeTimerNote;

impl NativeTimerNote {
    pub(super) fn note(
        companions: &[NativeCompanionInput],
        target: NativeTarget,
    ) -> Result<Option<String>, Failure> {
        let timers = companions
            .iter()
            .filter(|input| Self::silent(input, target))
            .map(Self::timers)
            .collect::<Result<Vec<_>, _>>()?
            .concat();
        Ok(Self::text(&timers, target))
    }

    fn silent(input: &NativeCompanionInput, target: NativeTarget) -> bool {
        let host_runs = input.application_provider && target == NativeTarget::Macos;
        [input.web_assembly, host_runs] == [false; 2]
    }

    fn timers(input: &NativeCompanionInput) -> Result<Vec<String>, Failure> {
        let timers = ServiceTimers::read(&input.snapshot_root, &input.source, &input.class)?;
        Ok(timers
            .iter()
            .map(|timer| format!("{}.{}", input.class, timer.method))
            .collect())
    }

    fn text(timers: &[String], target: NativeTarget) -> Option<String> {
        (!timers.is_empty()).then(|| {
            format!(
                "Note: Every does not run in this service, because it is linked into the app, so nothing calls {}. {} (ADR 0151).",
                timers.join(", "),
                Self::advice(target)
            )
        })
    }

    fn advice(target: NativeTarget) -> &'static str {
        if target == NativeTarget::Macos {
            return "Put the timer in a Rust service with application lifetime, which the macOS host runs, or in a JavaScript or TypeScript page service";
        }
        "Put the timer in a JavaScript or TypeScript page service and publish an event that the linked service hears"
    }
}
