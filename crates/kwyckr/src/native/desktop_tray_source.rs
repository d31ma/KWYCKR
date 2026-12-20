use super::desktop_menu_items::DesktopMenuItems;
use super::native_tray_icon::NativeTrayIcon;
use yckr_core::native_config::NativeApplication;
use yckr_core::native_tray::NativeTray;

pub(super) struct DesktopTraySource;

impl DesktopTraySource {
    const ABSENT: &'static str = "#define KWYCKR_TRAY_COUNT 0\n";
    const ROW_TYPE: &'static str = "typedef struct {
  const char *id;
  const char *icon;
  const wchar_t *icon_file;
  const char *tooltip;
  int first;
  int count;
} KwyckrTraySetting;
";

    pub(super) fn c_settings(
        application: &NativeApplication,
        mnemonic: char,
        quit: &str,
    ) -> String {
        if application.trays.is_empty() {
            return Self::ABSENT.to_owned();
        }
        Self::declared(application, mnemonic, quit)
    }

    fn declared(application: &NativeApplication, mnemonic: char, quit: &str) -> String {
        let trays = &application.trays;
        let label = application
            .name
            .replace(mnemonic, &format!("{mnemonic}{mnemonic}"));
        format!(
            "#define KWYCKR_TRAY_COUNT {}\n#define KWYCKR_TRAY_CLOSE_HIDES {}\n#define KWYCKR_TRAY_OPEN_LABEL {}\n#define KWYCKR_TRAY_QUIT_LABEL {}\n{}static const KwyckrTraySetting KWYCKR_TRAY_ITEMS[] = {{\n  {}\n}};\n",
            trays.len(),
            u8::from(trays.iter().any(|tray| tray.close_hides_window)),
            DesktopMenuItems::quoted(&format!("Open {label}")),
            DesktopMenuItems::quoted(&format!("{quit} {label}")),
            Self::ROW_TYPE,
            Self::rows(application).join(",\n  "),
        )
    }

    fn rows(application: &NativeApplication) -> Vec<String> {
        let window_items = application.menus.items().count() - application.menus.tray.len();
        application
            .trays
            .iter()
            .enumerate()
            .scan(window_items, |first, (index, tray)| {
                let row = Self::row(tray, &application.name, index, *first);
                *first += tray.items.len();
                Some(row)
            })
            .collect()
    }

    fn row(tray: &NativeTray, name: &str, index: usize, first: usize) -> String {
        format!(
            "{{{}, {}, L\"{}\", {}, {first}, {}}}",
            tray.id
                .as_deref()
                .map_or_else(|| String::from("NULL"), DesktopMenuItems::quoted),
            DesktopMenuItems::quoted(tray.icon_path()),
            NativeTrayIcon::windows_file(index),
            DesktopMenuItems::quoted(tray.tooltip_or(name)),
            tray.items.len(),
        )
    }
}
