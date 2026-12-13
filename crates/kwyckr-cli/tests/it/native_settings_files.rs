#![allow(clippy::expect_used)]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub struct NativeSettingsFiles;

impl NativeSettingsFiles {
    const MANIFEST_SECTION: &'static str = "native";
    const MANIFEST: &'static str = "client/manifest.json";
    const LOCAL: &'static str = "application.local.json";

    pub fn write(project: &Path, settings: &[(&str, &str)]) {
        for (key, value) in settings {
            Self::write_one(project, key, value);
        }
    }

    fn write_one(project: &Path, key: &str, value: &str) {
        let parts: Vec<&str> = key.split('.').collect();
        let file = Self::file(project, parts[0]);
        let mut document = Self::document(&file);
        document[parts[0]][parts[1]][parts[2]] = Value::String(String::from(value));
        fs::write(&file, document.to_string()).expect("settings file");
    }

    fn file(project: &Path, section: &str) -> PathBuf {
        if section == Self::MANIFEST_SECTION {
            return project.join(Self::MANIFEST);
        }
        project.join(Self::LOCAL)
    }

    fn document(file: &Path) -> Value {
        fs::read_to_string(file).map_or(Value::Null, |text| {
            serde_json::from_str(&text).expect("settings json")
        })
    }
}
