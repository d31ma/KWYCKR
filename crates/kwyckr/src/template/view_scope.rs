use super::view_type::ViewType;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub(super) struct ViewScope {
    loops: BTreeMap<String, ViewType>,
    properties: BTreeMap<String, ViewType>,
    open: bool,
}

impl ViewScope {
    pub(super) fn component(properties: BTreeMap<String, ViewType>) -> Self {
        Self {
            properties,
            ..Self::default()
        }
    }

    pub(super) fn exported() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub(super) fn with_loop(&self, binding: &str, item: ViewType) -> Self {
        let mut inner = self.clone();
        let names: Vec<&str> = binding
            .split(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
            .filter(|name| !name.is_empty())
            .collect();
        let item = Self::only_item(names.len(), item);
        let bindings = names
            .into_iter()
            .map(|name| (name.to_owned(), item.clone()));
        inner.loops.extend(bindings);
        inner
    }

    fn only_item(names: usize, item: ViewType) -> ViewType {
        match names {
            1 => item,
            _ => ViewType::Unknown,
        }
    }

    pub(super) fn name(&self, name: &str) -> Option<&ViewType> {
        self.loops.get(name).or_else(|| self.property(name))
    }

    pub(super) fn property(&self, name: &str) -> Option<&ViewType> {
        self.properties.get(name)
    }

    pub(super) const fn is_open(&self) -> bool {
        self.open
    }
}
