#[Service]
#[derive(Default)]
struct StatusService {
    page_visibility: PageVisibility,
    online: bool,
    visible: bool,
    scheme: String,
}

impl StatusService {
    #[OnEvent({"replay":true})]
    fn connectivity_changed(&mut self, changed: ConnectivityChanged) {
        self.online = changed.online;
    }

    #[OnEvent({"replay":true})]
    fn preferences_changed(&mut self, changed: PreferencesChanged) {
        self.scheme = changed.scheme;
    }

    fn check(&mut self) {
        self.visible = self.page_visibility.visible().unwrap_or(true);
    }
}
