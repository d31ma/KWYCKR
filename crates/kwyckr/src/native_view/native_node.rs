use super::native_control_kind::NativeControlKind;
use super::native_event_kind::NativeEventKind;
use super::native_value::NativeValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeNode {
    pub id: String,
    pub kind: NativeControlKind,
    #[serde(default)]
    pub properties: BTreeMap<String, NativeValue>,
    #[serde(default)]
    pub events: BTreeMap<NativeEventKind, String>,
    #[serde(default)]
    pub children: Vec<NativeNode>,
}

impl NativeNode {
    #[must_use]
    pub fn event_methods(&self) -> Vec<String> {
        let mut methods = Vec::new();
        Self::collect_methods(self, &mut methods);
        methods
    }

    fn collect_methods(node: &NativeNode, methods: &mut Vec<String>) {
        methods.extend(node.events.values().cloned());
        for child in &node.children {
            Self::collect_methods(child, methods);
        }
    }
}
