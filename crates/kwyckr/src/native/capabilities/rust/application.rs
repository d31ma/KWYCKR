#[derive(Clone, Copy, Debug, Default)]
pub struct Application;

impl Application {
    const OPERATION: &'static str = "application.quit";
    const DENIED: &'static str =
        "This application may not quit itself. Add \"quit\" to tac.nativeCapabilities in client/manifest.json.";
    const UNSUPPORTED: &'static str = "This target cannot quit the application from a service yet.";

    pub fn quit(&self) -> Result<(), String> {
        let host = TrayItem::host().map_err(|_| Self::UNSUPPORTED.to_owned())?;
        NativeApplicationServices::require_thread()?;
        Self::answered(&host.invoke(Self::OPERATION, "{}"))
    }

    fn answered(answer: &str) -> Result<(), String> {
        let values = TacScanner::new(answer).object();
        tac_entry(&values, "ok")
            .is_some_and(TacValue::as_flag)
            .then_some(())
            .ok_or_else(|| Self::problem(tac_entry_text(&values, "error")).to_owned())
    }

    fn problem(code: Option<&String>) -> &'static str {
        match code.map(String::as_str) {
            Some("denied") => Self::DENIED,
            _ => Self::UNSUPPORTED,
        }
    }
}
