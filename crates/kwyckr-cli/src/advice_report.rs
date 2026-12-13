use kwyckr::SimplerForms;
use kwyckr::TerminalText;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

type AdvicePass = Box<dyn FnOnce() + Send>;

#[derive(Clone)]
pub struct AdviceReport {
    pending: Arc<Mutex<Option<AdvicePass>>>,
}

impl AdviceReport {
    #[must_use]
    pub fn simpler_forms(project: &Path) -> Self {
        let project = project.to_path_buf();
        Self::new(Box::new(move || {
            TerminalText::error_block(&SimplerForms::report(&project));
        }))
    }

    #[must_use]
    pub fn none() -> Self {
        Self::new(Box::new(|| {}))
    }

    #[must_use]
    pub fn new(pass: AdvicePass) -> Self {
        Self {
            pending: Arc::new(Mutex::new(Some(pass))),
        }
    }

    pub fn start_once(&self) {
        let pass = self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        Self::spawn(pass);
    }

    fn spawn(pass: Option<AdvicePass>) {
        if let Some(pass) = pass {
            let _detached = std::thread::spawn(pass);
        }
    }
}
