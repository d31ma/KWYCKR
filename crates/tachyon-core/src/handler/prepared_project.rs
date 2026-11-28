use super::{DeclaredHandler, HandlerSource};
use crate::project::ScheduledWorker;
use crate::{Failure, Project, ProjectDiscovery};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use tachyon_diagnostics::Diagnostic;

#[derive(Clone, Debug)]
pub struct PreparedProject {
    project: Project,
    sources: BTreeMap<String, HandlerSource>,
}

impl PreparedProject {
    pub fn discover(root: impl AsRef<Path>) -> Result<Self, Failure> {
        Self::prepare(ProjectDiscovery::discover(root)?)
    }

    pub fn prepare(project: Project) -> Result<Self, Failure> {
        let capability = project.capability();
        let mut sources = BTreeMap::new();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        for declared in project.invocation_sources() {
            Self::prepare_one(declared, &capability, &mut sources, &mut diagnostics);
        }
        if !diagnostics.is_empty() {
            return Err(Failure::new(diagnostics));
        }
        Ok(Self { project, sources })
    }

    fn prepare_one(
        declared: &Arc<DeclaredHandler>,
        capability: &cap_std::fs::Dir,
        sources: &mut BTreeMap<String, HandlerSource>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if sources.contains_key(declared.relative_path()) {
            return;
        }
        match HandlerSource::prepare(declared, capability) {
            Ok(source) => {
                sources.insert(String::from(declared.relative_path()), source);
            }
            Err(failure) => diagnostics.extend_from_slice(failure.diagnostics()),
        }
    }

    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    #[must_use]
    pub fn into_project(self) -> Project {
        self.project
    }

    pub(crate) fn source(&self, declared: &DeclaredHandler) -> &HandlerSource {
        &self.sources[declared.relative_path()]
    }

    pub(crate) fn middleware(&self) -> Option<&HandlerSource> {
        self.project
            .middleware()
            .map(|declared| self.source(declared))
    }

    pub(crate) fn identity_provider(&self) -> Option<&HandlerSource> {
        self.project
            .identity_provider()
            .map(|declared| self.source(declared))
    }

    pub(crate) fn invocation_sources(&self) -> impl Iterator<Item = &HandlerSource> + '_ {
        self.project
            .invocation_sources()
            .map(|declared| self.source(declared))
    }

    pub(crate) fn workers(&self) -> &[ScheduledWorker] {
        self.project.workers()
    }
}
