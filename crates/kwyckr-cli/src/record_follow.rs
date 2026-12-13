use crate::frontend_life::FrontendLife;
use crate::peer_link::PeerLink;
use crate::record_reader::RecordReader;
use crate::status_call::StatusCall;
use std::path::PathBuf;
use std::sync::Arc;
use yckr_cli::utils::TerminalLine;
use yckr_serve::backend_status::BackendStatus;

pub struct RecordFollow {
    root: PathBuf,
    refused: Option<PeerLink>,
    unusable: bool,
    life: Arc<FrontendLife>,
}

impl RecordFollow {
    const UNUSABLE: &'static str = "yckr: backend record cannot be used; keeping the current link";
    const LINK_WORDS: [&'static str; 2] = ["linked to", "switched to"];

    #[must_use]
    pub const fn new(root: PathBuf, unusable: bool, life: Arc<FrontendLife>) -> Self {
        Self {
            root,
            refused: None,
            unusable,
            life,
        }
    }

    pub async fn next(&mut self, current: Option<&PeerLink>) -> Option<PeerLink> {
        let record = RecordReader::usable(&self.root);
        self.note_reading(record.is_some());
        let candidate = record.filter(|found| Self::differs(found, current))?;
        let status = StatusCall::ask(candidate.address, &candidate.secret).await;
        self.answered(candidate, status, current.is_some())
    }

    fn note_reading(&mut self, usable: bool) {
        let newly_unusable = [usable, self.unusable] == [false, false];
        self.unusable = !usable;
        Self::print_when(newly_unusable, Self::UNUSABLE);
    }

    fn differs(found: &PeerLink, current: Option<&PeerLink>) -> bool {
        !current.is_some_and(|linked| linked.same_as(found))
    }

    fn answered(
        &mut self,
        candidate: PeerLink,
        status: Option<BackendStatus>,
        switching: bool,
    ) -> Option<PeerLink> {
        let Some(status) = status else {
            self.refuse(candidate);
            return None;
        };
        self.refused = None;
        let words = Self::LINK_WORDS[usize::from(switching)];
        TerminalLine::error(&format!(
            "yckr: {words} kyckr {} at {}",
            status.version, candidate.address
        ));
        self.life.linked(&status.version, candidate.address, words);
        Some(candidate)
    }

    fn refuse(&mut self, candidate: PeerLink) {
        let repeated = self
            .refused
            .as_ref()
            .is_some_and(|refused| refused.same_as(&candidate));
        let line = format!(
            "yckr: new backend record at {} does not answer status; keeping the current link",
            candidate.address
        );
        Self::print_when(!repeated, &line);
        self.refused = Some(candidate);
    }

    fn print_when(print: bool, line: &str) {
        if print {
            TerminalLine::error(line);
        }
    }
}
