struct NativeServiceTimers;

impl NativeServiceTimers {
    const RAN: i32 = 0;
    const SKIPPED: i32 = 1;
    const FAILED: i32 = 2;

    fn milliseconds(timers: &[NativeServiceTimer], index: u32) -> u64 {
        Self::at(timers, index).map_or(0, |timer| timer.milliseconds)
    }

    fn name(timers: &[NativeServiceTimer], index: u32) -> *const core::ffi::c_char {
        Self::at(timers, index).map_or(core::ptr::null(), |timer| timer.name.as_ptr())
    }

    fn run(timers: &[NativeServiceTimer], index: u32) -> i32 {
        Self::at(timers, index).map_or(Self::FAILED, Self::claimed)
    }

    fn at(timers: &[NativeServiceTimer], index: u32) -> Option<&NativeServiceTimer> {
        usize::try_from(index)
            .ok()
            .and_then(|index| timers.get(index))
    }

    fn claimed(timer: &NativeServiceTimer) -> i32 {
        let idle = !tac_handling().with(|handling| handling.replace(true));
        idle.then(|| Self::finished(timer)).unwrap_or(Self::SKIPPED)
    }

    fn finished(timer: &NativeServiceTimer) -> i32 {
        let result = std::panic::catch_unwind(timer.run);
        tac_handling().with(|handling| handling.set(false));
        [Self::FAILED, Self::RAN][usize::from(matches!(result, Ok(Ok(()))))]
    }
}
