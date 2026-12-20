use yckr_core::native_config::NativeApplication;
use yckr_core::native_menu_entry::NativeMenuEntry;
use yckr_core::native_tray::NativeTray;
use yckr_core::native_tray_window::NativeTrayWindow;
use yckr_core::quoted_string_escape::quoted_string_escape;

pub(super) struct MacOsTraySource;

impl MacOsTraySource {
    const POLICIES: [&'static str; 2] = [".accessory", ".regular"];
    const HIDES: [&'static str; 2] = ["false", "true"];
    const AGENT: [&'static str; 2] = ["\n<key>LSUIElement</key><true/>", ""];

    pub(super) fn install(application: &NativeApplication) -> String {
        application
            .trays
            .iter()
            .rev()
            .map(|tray| Self::declared(tray, &application.name))
            .collect::<Vec<_>>()
            .join("\n        ")
    }

    pub(super) fn hides_window(application: &NativeApplication) -> &'static str {
        Self::HIDES[usize::from(application.trays.iter().any(|tray| tray.close_hides_window))]
    }

    pub(super) fn activation_policy(application: &NativeApplication) -> &'static str {
        Self::POLICIES[usize::from(Self::shows_dock_icon(application))]
    }

    pub(super) fn plist_entry(application: &NativeApplication) -> &'static str {
        Self::AGENT[usize::from(Self::shows_dock_icon(application))]
    }

    fn shows_dock_icon(application: &NativeApplication) -> bool {
        application.trays.iter().all(NativeTray::shows_dock_icon)
    }

    fn declared(tray: &NativeTray, name: &str) -> String {
        let items = tray
            .items
            .iter()
            .map(Self::item)
            .collect::<Vec<_>>()
            .join(",\n");
        format!(
            "MacOsTrayCalls.trays.append(MacOsTray(\"{}\", \"{}\", \"{}\", {}, \"{}\", [{items}], kwyckrMenuReady, kwyckrMenuPerform, {{ [weak self] (route: String?) -> Void in self?.showWindow(route) }}, {{ [weak self] () -> Bool in self?.webView != nil }}))\n        Telemetry.shared.record(MacOsTrayCalls.trays.last?.iconEvent ?? \"tray.icon.missing\"){}",
            quoted_string_escape(tray.id.as_deref().unwrap_or_default()),
            quoted_string_escape(name),
            quoted_string_escape(tray.icon_path()),
            tray.template,
            quoted_string_escape(tray.tooltip_or(name)),
            Self::window(tray, name),
        )
    }

    fn window(tray: &NativeTray, name: &str) -> String {
        tray.window.as_ref().map_or_else(String::new, |window| {
            Self::attached(window, tray.tooltip_or(name))
        })
    }

    fn attached(window: &NativeTrayWindow, label: &str) -> String {
        format!(
            "\n        MacOsTrayCalls.trays.last?.attach(MacOsTrayWindow(\"{}\", NSSize(width: {}, height: {}), {}, {{ [weak self] () -> WKWebView in self?.trayPage(\"{}\") ?? WKWebView() }}, {{ (event: String) -> Void in Telemetry.shared.record(event) }}))",
            quoted_string_escape(label),
            window.width,
            window.height,
            window.close_on_blur,
            quoted_string_escape(&window.page),
        )
    }

    fn item(entry: &NativeMenuEntry) -> String {
        format!(
            "MacOsTrayItem(id: \"{}\", label: \"{}\", route: \"{}\", event: \"{}\")",
            quoted_string_escape(&entry.id),
            quoted_string_escape(&entry.label),
            quoted_string_escape(entry.route.as_deref().unwrap_or_default()),
            entry
                .action
                .as_ref()
                .and_then(|action| action.event.as_deref())
                .unwrap_or_default(),
        )
    }
}
