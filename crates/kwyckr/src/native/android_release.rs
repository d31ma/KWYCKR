use super::signing_password_file::SigningPasswordFile;
use crate::Failure;
use crate::KwyckrCode;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use yckr_core::failure::diagnostic;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AndroidRelease {
    keystore: PathBuf,
    key_alias: String,
    keystore_password_file: PathBuf,
    key_password_file: Option<PathBuf>,
}

impl AndroidRelease {
    pub(super) const KEYSTORE: &'static str = super::NativeSettings::ANDROID_KEYSTORE;
    pub(super) const KEYSTORE_PASSWORD_FILE: &'static str =
        super::NativeSettings::ANDROID_KEYSTORE_PASSWORD_FILE;
    pub(super) const KEY_ALIAS: &'static str = super::NativeSettings::ANDROID_KEY_ALIAS;
    pub(super) const KEY_PASSWORD_FILE: &'static str =
        super::NativeSettings::ANDROID_KEY_PASSWORD_FILE;
    pub(super) const GRADLE_TASKS: [&'static str; 2] = ["assembleRelease", "bundleRelease"];
    pub(super) const BUILT_APK: &'static str = "app/build/outputs/apk/release/app-release.apk";
    pub(super) const BUILT_BUNDLE: &'static str =
        "app/build/outputs/bundle/release/app-release.aab";
    const REQUIRED: [&'static str; 3] = [
        Self::KEYSTORE,
        Self::KEYSTORE_PASSWORD_FILE,
        Self::KEY_ALIAS,
    ];
    const HELP: &'static str = "In application.local.json, set signing.android.keystore to the \
         keystore file, signing.android.keystorePasswordFile to a file outside the project that \
         holds its password, and signing.android.keyAlias to the key's alias. Set \
         signing.android.keyPasswordFile only when the key has its own password. To build a \
         debug APK instead, remove --release.";

    pub(super) fn from_environment(
        lookup: impl Fn(&str) -> Option<OsString>,
        working_directory: &Path,
    ) -> Result<Self, Failure> {
        Self::require_variables(&lookup)?;
        let path = |name: &str| working_directory.join(lookup(name).unwrap_or_default());
        let keystore = path(Self::KEYSTORE);
        Self::require_file(&keystore)?;
        let keystore_password_file = path(Self::KEYSTORE_PASSWORD_FILE);
        Self::require_password_file(
            Self::KEYSTORE_PASSWORD_FILE,
            &keystore_password_file,
            working_directory,
        )?;
        let key_password_file = lookup(Self::KEY_PASSWORD_FILE)
            .filter(|value| !value.is_empty())
            .map(|value| working_directory.join(value));
        Self::require_key_password_file(key_password_file.as_deref(), working_directory)?;
        let key_alias = lookup(Self::KEY_ALIAS)
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Self {
            keystore,
            key_alias,
            keystore_password_file,
            key_password_file,
        })
    }

    fn require_variables(lookup: &impl Fn(&str) -> Option<OsString>) -> Result<(), Failure> {
        let missing: Vec<&str> = Self::REQUIRED
            .into_iter()
            .filter(|name| lookup(name).is_none_or(|value| value.is_empty()))
            .collect();
        missing.is_empty().then_some(()).ok_or_else(|| {
            Self::failure(&format!(
                "A release Android build is signed with a keystore, but \
                 these settings are missing: {}.",
                missing.join(", ")
            ))
        })
    }

    fn require_file(keystore: &Path) -> Result<(), Failure> {
        keystore.is_file().then_some(()).ok_or_else(|| {
            Self::failure(&format!(
                "signing.android.keystore names '{}', which is not a keystore file.",
                keystore.display()
            ))
        })
    }

    fn require_key_password_file(file: Option<&Path>, project: &Path) -> Result<(), Failure> {
        let Some(file) = file else {
            return Ok(());
        };
        Self::require_password_file(Self::KEY_PASSWORD_FILE, file, project)
    }

    fn require_password_file(key: &str, file: &Path, project: &Path) -> Result<(), Failure> {
        SigningPasswordFile::check(key, file, project).map_err(|message| Self::failure(&message))
    }

    pub(super) fn gradle_properties(&self) -> Vec<String> {
        let key_password_file = self
            .key_password_file
            .as_ref()
            .unwrap_or(&self.keystore_password_file);
        vec![
            Self::gradle_property(Self::KEYSTORE, &self.keystore.display()),
            Self::gradle_property(Self::KEY_ALIAS, &self.key_alias),
            Self::gradle_property(
                Self::KEYSTORE_PASSWORD_FILE,
                &self.keystore_password_file.display(),
            ),
            Self::gradle_property(Self::KEY_PASSWORD_FILE, &key_password_file.display()),
        ]
    }

    fn gradle_property(name: &str, value: &dyn Display) -> String {
        format!("-P{name}={value}")
    }

    pub(super) fn gradle_signing_config() -> String {
        format!(
            r#"  signingConfigs {{
    create("release") {{
      providers.gradleProperty("{keystore}").orNull?.let {{ storeFile = file(it) }}
      storePassword = providers.gradleProperty("{keystore_password_file}").orNull?.let {{ file(it).readText().trimEnd('\r', '\n') }}
      keyAlias = providers.gradleProperty("{key_alias}").orNull
      keyPassword = providers.gradleProperty("{key_password_file}").orNull?.let {{ file(it).readText().trimEnd('\r', '\n') }}
    }}
  }}
"#,
            keystore = Self::KEYSTORE,
            keystore_password_file = Self::KEYSTORE_PASSWORD_FILE,
            key_alias = Self::KEY_ALIAS,
            key_password_file = Self::KEY_PASSWORD_FILE,
        )
    }

    fn failure(message: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1605),
            message,
            Some(String::from(Self::HELP)),
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::AndroidRelease;
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::path::Path;

    fn lookup<'values>(
        values: &'values BTreeMap<&'static str, String>,
    ) -> impl Fn(&str) -> Option<OsString> + 'values {
        |name| values.get(name).map(OsString::from)
    }

    fn password_file(folder: &Path, name: &str) -> String {
        let file = folder.join(name);
        std::fs::write(&file, "made-up-password\n").expect("password file");
        file.display().to_string()
    }

    fn signed(root: &Path, secrets: &Path) -> BTreeMap<&'static str, String> {
        std::fs::create_dir_all(root.join("keys")).expect("keys");
        std::fs::write(root.join("keys/upload.jks"), b"keystore").expect("keystore");
        BTreeMap::from([
            (AndroidRelease::KEYSTORE, String::from("keys/upload.jks")),
            (
                AndroidRelease::KEYSTORE_PASSWORD_FILE,
                password_file(secrets, "store.txt"),
            ),
            (AndroidRelease::KEY_ALIAS, String::from("upload")),
        ])
    }

    #[test]
    fn a_release_build_names_every_missing_signing_setting() {
        let root = tempfile::tempdir().expect("root");
        let mut values = BTreeMap::new();
        values.insert(AndroidRelease::KEY_ALIAS, String::from("upload"));
        let failure = AndroidRelease::from_environment(lookup(&values), root.path())
            .expect_err("missing keystore");
        let text = failure.to_string();
        assert!(text.contains("KW1605"));
        assert!(
            text.contains(
                "missing: signing.android.keystore, signing.android.keystorePasswordFile."
            )
        );
        assert!(!text.contains("upload"));
    }

    #[test]
    fn a_keystore_that_is_not_a_file_is_refused_before_gradle_runs() {
        let root = tempfile::tempdir().expect("root");
        let secrets = tempfile::tempdir().expect("secrets");
        let mut values = signed(root.path(), secrets.path());
        values.insert(AndroidRelease::KEYSTORE, String::from("missing.jks"));
        let failure = AndroidRelease::from_environment(lookup(&values), root.path())
            .expect_err("missing file");
        let text = failure.to_string();
        assert!(text.contains("missing.jks"));
        assert!(!text.contains("made-up-password"));
    }

    #[test]
    fn a_missing_password_file_is_refused_before_gradle_runs() {
        let root = tempfile::tempdir().expect("root");
        let secrets = tempfile::tempdir().expect("secrets");
        let mut values = signed(root.path(), secrets.path());
        let missing = secrets.path().join("absent.txt").display().to_string();
        values.insert(AndroidRelease::KEYSTORE_PASSWORD_FILE, missing);
        let text = AndroidRelease::from_environment(lookup(&values), root.path())
            .expect_err("missing password file")
            .to_string();
        assert!(
            text.contains("signing.android.keystorePasswordFile names"),
            "{text}"
        );
        assert!(text.contains("absent.txt"), "{text}");
    }

    #[test]
    fn a_password_file_inside_the_project_is_refused() {
        let root = tempfile::tempdir().expect("root");
        let secrets = tempfile::tempdir().expect("secrets");
        let mut values = signed(root.path(), secrets.path());
        values.insert(
            AndroidRelease::KEY_PASSWORD_FILE,
            password_file(root.path(), "key.txt"),
        );
        let text = AndroidRelease::from_environment(lookup(&values), root.path())
            .expect_err("password file in the project")
            .to_string();
        assert!(
            text.contains("signing.android.keyPasswordFile names a file inside the project folder"),
            "{text}"
        );
        assert!(!text.contains("made-up-password"), "{text}");
    }

    #[test]
    fn the_signing_files_and_the_key_alias_reach_gradle() {
        let root = tempfile::tempdir().expect("root");
        let secrets = tempfile::tempdir().expect("secrets");
        let values = signed(root.path(), secrets.path());
        let release =
            AndroidRelease::from_environment(lookup(&values), root.path()).expect("release");
        let keystore = root.path().join("keys/upload.jks").display().to_string();
        let password = secrets.path().join("store.txt").display().to_string();
        assert_eq!(
            release.gradle_properties(),
            vec![
                format!("-Psigning.android.keystore={keystore}"),
                String::from("-Psigning.android.keyAlias=upload"),
                format!("-Psigning.android.keystorePasswordFile={password}"),
                format!("-Psigning.android.keyPasswordFile={password}"),
            ]
        );
    }

    #[test]
    fn the_gradle_signing_config_reads_the_passwords_from_files() {
        let gradle = AndroidRelease::gradle_signing_config();
        assert!(gradle.contains("create(\"release\")"));
        for name in [
            AndroidRelease::KEYSTORE,
            AndroidRelease::KEYSTORE_PASSWORD_FILE,
            AndroidRelease::KEY_ALIAS,
            AndroidRelease::KEY_PASSWORD_FILE,
        ] {
            assert!(gradle.contains(&format!("providers.gradleProperty(\"{name}\")")));
        }
        assert!(gradle.contains("file(it).readText()"));
        assert!(!gradle.contains("System.getenv"));
        assert!(!gradle.contains("PASSWORD"));
    }
}
