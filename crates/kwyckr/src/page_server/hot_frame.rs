use super::page_version::PageVersion;

#[derive(Clone, Debug)]
pub(crate) struct HotFrame {
    text: String,
    first_build_id: Option<String>,
}

impl HotFrame {
    pub(crate) const fn new(text: String, first_build_id: Option<String>) -> Self {
        Self {
            text,
            first_build_id,
        }
    }

    pub(crate) fn is_shown_by(&self, page: &PageVersion) -> bool {
        page.shows(self.first_build_id.as_deref())
    }

    pub(crate) fn into_text(self) -> String {
        self.text
    }
}
