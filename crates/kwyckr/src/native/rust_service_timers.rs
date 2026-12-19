use super::rust_service_plan::RustServicePlan;
use crate::Failure;
use crate::events::EventTimer;

pub(super) struct RustServiceTimers;

impl RustServiceTimers {
    pub(super) const EXPORTS: &'static str = "#[unsafe(no_mangle)]\npub extern \"C\" fn native_service_timer_milliseconds(index: u32) -> u64 { NativeServiceTimers::milliseconds(TachyonRustServices::native_service_timers(), index) }\n#[unsafe(no_mangle)]\npub extern \"C\" fn native_service_timer_name(index: u32) -> *const core::ffi::c_char { NativeServiceTimers::name(TachyonRustServices::native_service_timers(), index) }\n#[unsafe(no_mangle)]\npub extern \"C\" fn native_service_timer_run(index: u32) -> i32 { NativeServiceTimers::run(TachyonRustServices::native_service_timers(), index) }\n";
    const SHAPE: &'static str = "An Every method of an application Service takes only &self and is not async. Keep the state behind a Mutex or an atomic, and start longer work on an own thread.";

    pub(super) fn table<'a>(
        services: impl Iterator<Item = &'a RustServicePlan>,
    ) -> Result<String, Failure> {
        let entries = services
            .filter(|service| service.application)
            .map(Self::entries)
            .collect::<Result<String, Failure>>()?;
        Ok(format!(
            "pub(super) fn native_service_timers() -> &'static [NativeServiceTimer] {{ &[{entries}] }}\n"
        ))
    }

    fn entries(service: &RustServicePlan) -> Result<String, Failure> {
        let source = Self::compact(service)?;
        service
            .timers()
            .map(|timer| Self::entry(service, &source, timer))
            .collect()
    }

    fn compact(service: &RustServicePlan) -> Result<String, Failure> {
        let masked = yckr_core::source_mask::masked_source(&service.path, &service.source)?;
        Ok(masked
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect())
    }

    fn entry(
        service: &RustServicePlan,
        source: &str,
        timer: &EventTimer,
    ) -> Result<String, Failure> {
        let answer =
            Self::answer(source, &timer.method).ok_or_else(|| Self::refusal(service, timer))?;
        let (name, method) = (&service.name, &timer.method);
        let work = Self::work(answer, &format!("service.{method}()"));
        Ok(format!(
            "NativeServiceTimer {{ name: c\"{name}.{method}\", milliseconds: {}, run: || tac_with_application_{name}(|service| {work}).and_then(|answer| answer) }},\n",
            timer.every
        ))
    }

    fn answer<'a>(source: &'a str, method: &str) -> Option<&'a str> {
        let (before, after) = source.split_once(&format!("fn{method}(&self)"))?;
        (!before.ends_with("async"))
            .then(|| after.split('{').next())
            .flatten()
    }

    fn work(answer: &str, call: &str) -> String {
        if Self::is_result(answer) {
            return format!(
                "{call}.map(|_| ()).map_err(|_| ::std::string::String::from(\"The timer method returned an error.\"))"
            );
        }
        format!("{{ let _ = {call}; ::core::result::Result::<(), ::std::string::String>::Ok(()) }}")
    }

    fn is_result(answer: &str) -> bool {
        answer
            .strip_prefix("->")
            .and_then(|kind| kind.split('<').next())
            .and_then(|path| path.rsplit("::").next())
            == Some("Result")
    }

    fn refusal(service: &RustServicePlan, timer: &EventTimer) -> Failure {
        service.failure(&format!(
            "{}.{}: {}",
            service.name,
            timer.method,
            Self::SHAPE
        ))
    }
}
