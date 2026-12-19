struct NativeServiceTimer {
    name: &'static core::ffi::CStr,
    milliseconds: u64,
    run: fn() -> Result<(), String>,
}
