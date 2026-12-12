use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum NativeValue {
    Flag(bool),
    Number(f64),
    Text(String),
}
