use std::path::{Path, PathBuf};

pub(super) struct JavaWebApis;

impl JavaWebApis {
    const HOST: (&'static str, &'static str) =
        ("TacWebHost", include_str!("prelude/TacWebHost.java"));
    const CLIENTS: [(&'static str, &'static str); 15] = [
        (
            "PreferenceStrings",
            include_str!("../../native/web_apis/PreferenceStrings.java"),
        ),
        (
            "BrowserPreferenceStrings",
            include_str!("../../native/web_apis/BrowserPreferenceStrings.java"),
        ),
        ("Clock", include_str!("../../native/web_apis/Clock.java")),
        (
            "SecureRandom",
            include_str!("../../native/web_apis/SecureRandom.java"),
        ),
        (
            "Connectivity",
            include_str!("../../native/web_apis/Connectivity.java"),
        ),
        (
            "PageVisibility",
            include_str!("../../native/web_apis/PageVisibility.java"),
        ),
        (
            "Preferences",
            include_str!("../../native/web_apis/Preferences.java"),
        ),
        (
            "Clipboard",
            include_str!("../../native/web_apis/Clipboard.java"),
        ),
        ("Share", include_str!("../../native/web_apis/Share.java")),
        (
            "Notifications",
            include_str!("../../native/web_apis/Notifications.java"),
        ),
        ("Push", include_str!("../../native/web_apis/Push.java")),
        (
            "Geolocation",
            include_str!("../../native/web_apis/Geolocation.java"),
        ),
        (
            "WindowControls",
            include_str!("../../native/web_apis/WindowControls.java"),
        ),
        ("Focus", include_str!("../../native/web_apis/Focus.java")),
        ("Files", include_str!("../../native/web_apis/Files.java")),
    ];
    const EVENTS_FILE: &'static str = "tachyon/TacWebEvents.java";
    const LATER_CLIENTS: [(&'static str, &'static str); 9] = [
        (
            "StorageSpace",
            include_str!("../../native/web_apis/StorageSpace.java"),
        ),
        (
            "Passkeys",
            include_str!("../../native/web_apis/Passkeys.java"),
        ),
        ("Peers", include_str!("../../native/web_apis/Peers.java")),
        ("Media", include_str!("../../native/web_apis/Media.java")),
        (
            "Recorder",
            include_str!("../../native/web_apis/Recorder.java"),
        ),
        (
            "CodeScanner",
            include_str!("../../native/web_apis/CodeScanner.java"),
        ),
        ("Crypto", include_str!("../../native/web_apis/Crypto.java")),
        ("Blobs", include_str!("../../native/web_apis/Blobs.java")),
        ("Locks", include_str!("../../native/web_apis/Locks.java")),
    ];
    const EXTENSION: &'static str = "java";

    pub(super) fn clients(folder: &Path, authored: &str) -> Vec<(PathBuf, String)> {
        std::iter::once(&Self::HOST)
            .chain(
                Self::CLIENTS
                    .iter()
                    .chain(Self::LATER_CLIENTS.iter())
                    .filter(|(name, _)| Self::needed(name, authored)),
            )
            .map(|(name, text)| Self::file(folder, name, text))
            .collect()
    }

    pub(super) fn events(authored: &str, own: &[String]) -> Option<(PathBuf, String)> {
        let records = yckr_core::web_event_sources::WebEventSources::java_used_by(authored, own);
        (!records.is_empty()).then(|| (PathBuf::from(Self::EVENTS_FILE), records))
    }

    fn needed(name: &str, authored: &str) -> bool {
        let token = match name {
            "BrowserPreferenceStrings" => "PreferenceStrings",
            _ => name,
        };
        authored.contains(token)
    }

    fn file(folder: &Path, name: &str, text: &str) -> (PathBuf, String) {
        let path = folder.join(name).with_extension(Self::EXTENSION);
        (path, String::from(text))
    }
}
