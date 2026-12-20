#[derive(Clone, Copy, Debug, Default)]
pub struct TrayItem;

impl TrayItem {
    const TEXT_LIMIT: usize = 127;
    const ICON_LIMIT: usize = 512;
    const ICON_ENDING: &'static str = ".png";
    const REFUSED_IN_ICON: [char; 5] = ['\\', ':', '?', '#', '%'];
    const REFUSED_PARTS: [&'static str; 3] = ["", ".", ".."];
    const WRONG_TITLE: &'static str =
        "A tray title must have at most 127 UTF-8 bytes and no control characters.";
    const WRONG_TOOLTIP: &'static str =
        "A tray tooltip must have 1 to 127 UTF-8 bytes and no control characters.";
    const WRONG_ICON: &'static str =
        "A tray icon must be a PNG file in the client bundle, such as /shared/assets/tray.png.";
    const NO_TITLE: &'static str =
        "Windows shows no text beside a tray icon. Use set_tooltip instead.";
    const NOT_DECLARED: &'static str =
        "This application has no tray item. Declare tac.application.tray in client/manifest.json.";
    const UNSUPPORTED: &'static str = "This target has no tray item.";

    pub fn set_title(&self, title: &str) -> Result<(), String> {
        Self::checked(Self::is_text(title), Self::WRONG_TITLE)?;
        Self::change("tray.title", title)
    }

    pub fn set_tooltip(&self, tooltip: &str) -> Result<(), String> {
        Self::checked(Self::is_tooltip(tooltip), Self::WRONG_TOOLTIP)?;
        Self::change("tray.tooltip", tooltip)
    }

    pub fn set_icon(&self, icon: &str) -> Result<(), String> {
        let file = icon.strip_prefix('/').unwrap_or(icon);
        Self::checked(Self::is_icon(file), Self::WRONG_ICON)?;
        Self::change("tray.icon", file)
    }

    fn checked(valid: bool, problem: &str) -> Result<(), String> {
        valid.then_some(()).ok_or_else(|| problem.to_owned())
    }

    fn is_text(text: &str) -> bool {
        [
            text.len() <= Self::TEXT_LIMIT,
            !text.contains(char::is_control),
        ] == [true; 2]
    }

    fn is_tooltip(text: &str) -> bool {
        [Self::is_text(text), !text.trim().is_empty()] == [true; 2]
    }

    fn is_icon(file: &str) -> bool {
        [
            file.len() <= Self::ICON_LIMIT,
            file.to_ascii_lowercase().ends_with(Self::ICON_ENDING),
            !file.contains(Self::REFUSED_IN_ICON),
            !file.contains(char::is_control),
            !file
                .split('/')
                .any(|part| Self::REFUSED_PARTS.contains(&part)),
        ] == [true; 5]
    }

    fn change(operation: &str, value: &str) -> Result<(), String> {
        let host = Self::host()?;
        NativeApplicationServices::require_thread()?;
        let request = TacValue::Object(vec![(
            String::from("value"),
            TacValue::Text(value.to_owned()),
        )]);
        Self::answered(&host.invoke(operation, &tac_write(&request)))
    }

    fn host() -> Result<NativeCapabilityAdapter, String> {
        NativeCapabilities::adapter()
            .lock()
            .ok()
            .map(|adapter| *adapter)
            .filter(|adapter| !matches!(adapter, NativeCapabilityAdapter::Unsupported))
            .ok_or_else(|| Self::UNSUPPORTED.to_owned())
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
            Some("icon") => Self::WRONG_ICON,
            Some("title") => Self::NO_TITLE,
            Some("undeclared") => Self::NOT_DECLARED,
            _ => Self::UNSUPPORTED,
        }
    }
}
