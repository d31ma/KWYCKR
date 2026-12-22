#[derive(Clone, Copy, Debug, Default)]
pub struct TrayItem {
    id: Option<&'static str>,
}

impl TrayItem {
    const TEXT_LIMIT: usize = 127;
    const ICON_LIMIT: usize = 512;
    const RUN_LIMIT: usize = 16;
    const COLOURS: [&'static str; 8] = [
        "default", "yellow", "red", "blue", "purple", "orange", "green", "secondary",
    ];
    const WRONG_RUNS: &'static str =
        "A tray title needs 1 to 16 runs, and the text of a run is never empty.";
    const WRONG_COLOUR: &'static str =
        "A run colour must be default, yellow, red, blue, purple, orange, green or secondary.";
    const ID_LIMIT: usize = 64;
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
    const UNKNOWN: &'static str = "This application has no tray item with this id. Use the id of an item in tac.application.tray in client/manifest.json.";
    const UNNAMED: &'static str = "This application has several tray items. Choose one with named, such as tray.named(\"processor\").";
    const UNSUPPORTED: &'static str = "This target has no tray item.";

    pub const fn named(&self, id: &'static str) -> Self {
        Self { id: Some(id) }
    }

    pub fn set_title(&self, title: &str) -> Result<(), String> {
        Self::checked(Self::is_text(title), Self::WRONG_TITLE)?;
        self.change("tray.title", title)
    }

    pub fn set_title_runs(&self, runs: &[(&str, &str)]) -> Result<(), String> {
        Self::checked(Self::are_runs(runs), Self::WRONG_RUNS)?;
        Self::checked(runs.iter().all(Self::is_coloured), Self::WRONG_COLOUR)?;
        let text = Self::joined(runs);
        Self::checked(Self::is_text(&text), Self::WRONG_TITLE)?;
        self.send("tray.runs", &text, Some(&Self::layout(runs)))
    }

    pub fn set_title_width(&self, sample: &str) -> Result<(), String> {
        Self::checked(Self::is_text(sample), Self::WRONG_TITLE)?;
        self.change("tray.width", sample)
    }

    pub fn set_tooltip(&self, tooltip: &str) -> Result<(), String> {
        Self::checked(Self::is_tooltip(tooltip), Self::WRONG_TOOLTIP)?;
        self.change("tray.tooltip", tooltip)
    }

    pub fn set_icon(&self, icon: &str) -> Result<(), String> {
        let file = icon.strip_prefix('/').unwrap_or(icon);
        Self::checked(Self::is_icon(file), Self::WRONG_ICON)?;
        self.change("tray.icon", file)
    }

    pub fn set_visible(&self, visible: bool) -> Result<(), String> {
        self.change("tray.visible", &visible.to_string())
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

    fn are_runs(runs: &[(&str, &str)]) -> bool {
        [
            (1..=Self::RUN_LIMIT).contains(&runs.len()),
            runs.iter().all(|(_, text)| !text.is_empty()),
        ] == [true; 2]
    }

    fn is_coloured(run: &(&str, &str)) -> bool {
        Self::COLOURS.contains(&run.0)
    }

    fn joined(runs: &[(&str, &str)]) -> String {
        runs.iter().map(|(_, text)| *text).collect()
    }

    fn layout(runs: &[(&str, &str)]) -> String {
        runs.iter()
            .map(|(colour, text)| format!("{colour}:{}", text.chars().count()))
            .collect::<Vec<_>>()
            .join(",")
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

    fn is_id(id: &str) -> bool {
        [
            (1..=Self::ID_LIMIT).contains(&id.len()),
            id.bytes().all(Self::is_id_byte),
        ] == [true; 2]
    }

    fn is_id_byte(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || b"._-".contains(&byte)
    }

    fn request(&self, value: &str, runs: Option<&str>) -> TacValue {
        let members = [("value", Some(value)), ("runs", runs), ("id", self.id)];
        TacValue::Object(
            members
                .into_iter()
                .filter_map(|(name, text)| Some((name.to_owned(), TacValue::Text(text?.to_owned()))))
                .collect(),
        )
    }

    fn change(&self, operation: &str, value: &str) -> Result<(), String> {
        self.send(operation, value, None)
    }

    fn send(&self, operation: &str, value: &str, runs: Option<&str>) -> Result<(), String> {
        Self::checked(self.id.is_none_or(Self::is_id), Self::UNKNOWN)?;
        let host = Self::host()?;
        NativeApplicationServices::require_thread()?;
        Self::answered(&host.invoke(operation, &tac_write(&self.request(value, runs))))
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
            Some("unknown") => Self::UNKNOWN,
            Some("unnamed") => Self::UNNAMED,
            _ => Self::UNSUPPORTED,
        }
    }
}
