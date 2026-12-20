#[derive(Clone, Debug)]
pub struct LoginItem {
    scope: std::rc::Rc<NativeCapabilityScope>,
}

impl Default for LoginItem {
    fn default() -> Self {
        Self {
            scope: NativeCapabilities::scope(),
        }
    }
}

impl LoginItem {
    pub fn status(&self) -> LoginItemStatus {
        self.answer("loginItem.status")
    }

    pub fn register(&self) -> LoginItemStatus {
        self.answer("loginItem.register")
    }

    pub fn unregister(&self) -> LoginItemStatus {
        self.answer("loginItem.unregister")
    }

    fn answer(&self, operation: &str) -> LoginItemStatus {
        LoginItemStatus::read(&self.scope.call(operation, Vec::new()))
    }
}
