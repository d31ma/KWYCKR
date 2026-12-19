use super::registry::NativeCompanionInput;
use crate::Failure;
use crate::tac_web::ServiceTimers;

pub(super) struct NativeTimerNote;

impl NativeTimerNote {
    pub(super) fn note(companions: &[NativeCompanionInput]) -> Result<Option<String>, Failure> {
        let timers = companions
            .iter()
            .filter(|input| !input.web_assembly)
            .map(Self::timers)
            .collect::<Result<Vec<_>, _>>()?
            .concat();
        Ok(Self::text(&timers))
    }

    fn timers(input: &NativeCompanionInput) -> Result<Vec<String>, Failure> {
        let timers = ServiceTimers::read(&input.snapshot_root, &input.source, &input.class)?;
        Ok(timers
            .iter()
            .map(|timer| format!("{}.{}", input.class, timer.method))
            .collect())
    }

    fn text(timers: &[String]) -> Option<String> {
        (!timers.is_empty()).then(|| {
            format!(
                "Note: Every does not run in a service that is linked into the app, so nothing calls {}. Put the timer in a JavaScript or TypeScript page service and publish an event that the linked service hears (ADR 0120).",
                timers.join(", ")
            )
        })
    }
}
