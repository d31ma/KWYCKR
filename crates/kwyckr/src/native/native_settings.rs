use crate::Failure;
use crate::MachineToolchains;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use yckr_core::config_failure::config_failure;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NativeSettings {
    values: BTreeMap<String, OsString>,
}

impl NativeSettings {
    pub const APPLE_TEAM_ID: &'static str = "native.apple.teamId";
    pub const ANDROID_CERTIFICATE_SHA256: &'static str = "native.android.certificateSha256";
    pub const WINDOWS_PUBLISHER: &'static str = "native.windows.publisher";
    pub const LINUX_MAINTAINER: &'static str = "native.linux.maintainer";
    pub const APPLE_NOTARY_PROFILE: &'static str = "signing.apple.notaryProfile";
    pub const MACOS_IDENTITY: &'static str = "signing.macos.identity";
    pub const MACOS_PROVISIONING_PROFILE: &'static str = "signing.macos.provisioningProfile";
    pub const IOS_IDENTITY: &'static str = "signing.ios.identity";
    pub const IOS_PROVISIONING_PROFILE: &'static str = "signing.ios.provisioningProfile";
    pub const ANDROID_KEYSTORE: &'static str = "signing.android.keystore";
    pub const ANDROID_KEY_ALIAS: &'static str = "signing.android.keyAlias";
    pub const ANDROID_KEYSTORE_PASSWORD_FILE: &'static str =
        "signing.android.keystorePasswordFile";
    pub const ANDROID_KEY_PASSWORD_FILE: &'static str = "signing.android.keyPasswordFile";
    pub const WINDOWS_CERTIFICATE: &'static str = "signing.windows.certificate";
    pub const WINDOWS_CERTIFICATE_PASSWORD_FILE: &'static str =
        "signing.windows.certificatePasswordFile";
    pub const WINDOWS_THUMBPRINT: &'static str = "signing.windows.thumbprint";
    pub const WINDOWS_TIMESTAMP_URL: &'static str = "signing.windows.timestampUrl";
    pub const APP_IMAGE_RUNTIME: &'static str = "signing.linux.appImageRuntime";
    const MANIFEST_FILE: &'static str = "client/manifest.json";
    const MANIFEST_SECTION: &'static str = "native";
    const LOCAL_SECTION: &'static str = "signing";
    const PATH_SEPARATORS: [char; 2] = ['/', '\\'];
    const MANIFEST_KEYS: [&'static str; 4] = [
        Self::APPLE_TEAM_ID,
        Self::ANDROID_CERTIFICATE_SHA256,
        Self::WINDOWS_PUBLISHER,
        Self::LINUX_MAINTAINER,
    ];
    const LOCAL_KEYS: [&'static str; 14] = [
        Self::APPLE_NOTARY_PROFILE,
        Self::MACOS_IDENTITY,
        Self::MACOS_PROVISIONING_PROFILE,
        Self::IOS_IDENTITY,
        Self::IOS_PROVISIONING_PROFILE,
        Self::ANDROID_KEYSTORE,
        Self::ANDROID_KEY_ALIAS,
        Self::ANDROID_KEYSTORE_PASSWORD_FILE,
        Self::ANDROID_KEY_PASSWORD_FILE,
        Self::WINDOWS_CERTIFICATE,
        Self::WINDOWS_CERTIFICATE_PASSWORD_FILE,
        Self::WINDOWS_THUMBPRINT,
        Self::WINDOWS_TIMESTAMP_URL,
        Self::APP_IMAGE_RUNTIME,
    ];
    const PATH_KEYS: [&'static str; 8] = [
        Self::MACOS_PROVISIONING_PROFILE,
        Self::IOS_PROVISIONING_PROFILE,
        Self::ANDROID_KEYSTORE,
        Self::ANDROID_KEYSTORE_PASSWORD_FILE,
        Self::ANDROID_KEY_PASSWORD_FILE,
        Self::WINDOWS_CERTIFICATE,
        Self::WINDOWS_CERTIFICATE_PASSWORD_FILE,
        Self::APP_IMAGE_RUNTIME,
    ];

    pub fn read(manifest_root: &Path, project_root: &Path) -> Result<Self, Failure> {
        let mut settings = Self::default();
        let manifest = manifest_root.join(Self::MANIFEST_FILE);
        Self::require_publishable_file(&manifest)?;
        settings.load(&manifest, Self::MANIFEST_SECTION, &Self::MANIFEST_KEYS)?;
        let local = Self::nearest_local_file(project_root);
        settings.load_optional(local.as_deref())?;
        Ok(settings)
    }

    pub fn require_publishable(source: &[u8], file: &Path) -> Result<(), Failure> {
        let document: Value = serde_json::from_slice(source).unwrap_or(Value::Null);
        Self::refuse_local_section(&document, file)?;
        let groups = Self::section(&document, file, Self::MANIFEST_SECTION)?;
        let entries = Self::entries(&groups, file, Self::MANIFEST_SECTION)?;
        Self::refuse_paths(&entries, file)
    }

    #[must_use]
    pub fn value(&self, key: &str) -> Option<OsString> {
        self.values.get(key).cloned()
    }

    #[must_use]
    pub fn text(&self, key: &str) -> Option<String> {
        self.value(key)
            .map(|value| value.to_string_lossy().into_owned())
    }

    fn require_publishable_file(manifest: &Path) -> Result<(), Failure> {
        let Ok(source) = std::fs::read(manifest) else {
            return Ok(());
        };
        Self::require_publishable(&source, manifest)
    }

    fn refuse_local_section(document: &Value, file: &Path) -> Result<(), Failure> {
        if document.get(Self::LOCAL_SECTION).is_none() {
            return Ok(());
        }
        Err(Self::problem(
            file,
            &format!(
                "it is published as the web app manifest, so it must not hold a \"{}\" object. Move it to {}",
                Self::LOCAL_SECTION,
                MachineToolchains::FILE
            ),
        ))
    }

    fn refuse_paths(entries: &[(String, String)], file: &Path) -> Result<(), Failure> {
        for (key, value) in entries {
            Self::refuse_path(key, value, file)?;
        }
        Ok(())
    }

    fn refuse_path(key: &str, value: &str, file: &Path) -> Result<(), Failure> {
        if !value.contains(Self::PATH_SEPARATORS) {
            return Ok(());
        }
        Err(Self::problem(
            file,
            &format!(
                "{key} looks like a file path, and this file is published. Paths go in {}",
                MachineToolchains::FILE
            ),
        ))
    }

    fn nearest_local_file(start: &Path) -> Option<PathBuf> {
        start
            .ancestors()
            .map(|folder| folder.join(MachineToolchains::FILE))
            .find(|file| file.is_file())
    }

    fn load_optional(&mut self, local: Option<&Path>) -> Result<(), Failure> {
        let Some(local) = local else {
            return Ok(());
        };
        self.load(local, Self::LOCAL_SECTION, &Self::LOCAL_KEYS)
    }

    fn load(&mut self, file: &Path, section: &str, allowed: &[&str]) -> Result<(), Failure> {
        let document = Self::document(file)?;
        let groups = Self::section(&document, file, section)?;
        let entries = Self::entries(&groups, file, section)?;
        self.keep(entries, file, allowed)
    }

    fn document(file: &Path) -> Result<Value, Failure> {
        let Ok(text) = std::fs::read_to_string(file) else {
            return Ok(Value::Null);
        };
        serde_json::from_str(&text).map_err(|error| Self::problem(file, &error.to_string()))
    }

    fn section(
        document: &Value,
        file: &Path,
        section: &str,
    ) -> Result<Map<String, Value>, Failure> {
        match document.get(section) {
            None => Ok(Map::new()),
            Some(Value::Object(groups)) => Ok(groups.clone()),
            Some(_) => Err(Self::problem(
                file,
                &format!("\"{section}\" must be an object"),
            )),
        }
    }

    fn entries(
        groups: &Map<String, Value>,
        file: &Path,
        section: &str,
    ) -> Result<Vec<(String, String)>, Failure> {
        let mut entries = Vec::new();
        for (group, members) in groups {
            entries.extend(Self::group_entries(
                members,
                file,
                &format!("{section}.{group}"),
            )?);
        }
        Ok(entries)
    }

    fn group_entries(
        members: &Value,
        file: &Path,
        prefix: &str,
    ) -> Result<Vec<(String, String)>, Failure> {
        let Value::Object(members) = members else {
            return Err(Self::problem(
                file,
                &format!("\"{prefix}\" must be an object"),
            ));
        };
        let mut entries = Vec::new();
        for (name, value) in members {
            entries.push(Self::entry(value, file, format!("{prefix}.{name}"))?);
        }
        Ok(entries)
    }

    fn entry(value: &Value, file: &Path, key: String) -> Result<(String, String), Failure> {
        match value {
            Value::String(text) => Ok((key, text.clone())),
            _ => Err(Self::problem(file, &format!("{key} must be text"))),
        }
    }

    fn keep(
        &mut self,
        entries: Vec<(String, String)>,
        file: &Path,
        allowed: &[&str],
    ) -> Result<(), Failure> {
        for (key, value) in entries {
            Self::require_allowed(&key, file, allowed)?;
            let value = Self::located(&key, value, file);
            self.values.insert(key, value);
        }
        Ok(())
    }

    fn require_allowed(key: &str, file: &Path, allowed: &[&str]) -> Result<(), Failure> {
        if allowed.contains(&key) {
            return Ok(());
        }
        Err(Self::problem(
            file,
            &format!(
                "{key} is not a setting of this file. Public app ids ({}) go in client/manifest.json; machine signing items ({}) go in {}",
                Self::MANIFEST_KEYS.join(", "),
                Self::LOCAL_KEYS.join(", "),
                MachineToolchains::FILE
            ),
        ))
    }

    fn located(key: &str, value: String, file: &Path) -> OsString {
        if !Self::PATH_KEYS.contains(&key) {
            return OsString::from(value);
        }
        let folder = file.parent().unwrap_or_else(|| Path::new(""));
        folder.join(value).into_os_string()
    }

    fn problem(file: &Path, message: &str) -> Failure {
        config_failure(&format!("{} cannot be used: {message}.", file.display()))
    }
}
