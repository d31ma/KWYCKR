use super::native_view_use::NativeViewUse;
use super::{ServiceDefinition, ServiceRegistry, TemplateNode};
use crate::Failure;
use crate::native_view::NativeViewError;
use std::fs;
use yckr_core::failure::{diagnostic, source_span};

pub(crate) struct NativeViewCheck;

impl NativeViewCheck {
    const BUILDER_TYPE: &'static str = "NativeViewBuilder";
    const HELP: &'static str = "A native view needs a service method that takes a NativeViewBuilder, and HTML content for targets without a native toolkit.";

    pub(crate) fn run(
        services: &ServiceRegistry,
        component: &str,
        nodes: &[TemplateNode],
    ) -> Result<(), Failure> {
        NativeViewUse::all_in(nodes)
            .iter()
            .try_for_each(|found| Self::check(services, component, found))
    }

    fn check(
        services: &ServiceRegistry,
        component: &str,
        found: &NativeViewUse<'_>,
    ) -> Result<(), Failure> {
        Self::check_use(services, component, found)
            .map_err(|error| Self::failure(found.node, &error))
    }

    fn check_use(
        services: &ServiceRegistry,
        component: &str,
        found: &NativeViewUse<'_>,
    ) -> Result<(), NativeViewError> {
        Self::check_content(component, found)?;
        let service = Self::service(services, component, found)?;
        Self::check_method(service, found)
    }

    fn check_content(component: &str, found: &NativeViewUse<'_>) -> Result<(), NativeViewError> {
        if found.has_content {
            return Ok(());
        }
        Err(NativeViewError::MissingWebContent {
            component: component.to_owned(),
        })
    }

    fn service<'registry>(
        services: &'registry ServiceRegistry,
        component: &str,
        found: &NativeViewUse<'_>,
    ) -> Result<&'registry ServiceDefinition, NativeViewError> {
        services
            .get(&found.service)
            .ok_or_else(|| NativeViewError::UnknownService {
                component: component.to_owned(),
                service: found.service.clone(),
            })
    }

    fn check_method(
        service: &ServiceDefinition,
        found: &NativeViewUse<'_>,
    ) -> Result<(), NativeViewError> {
        let source = Self::source(service);
        if Self::has_view_method(&source, &found.view) {
            return Ok(());
        }
        Err(NativeViewError::UnknownViewMethod {
            service: found.service.clone(),
            method: found.view.clone(),
        })
    }

    fn source(service: &ServiceDefinition) -> String {
        service
            .script_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default()
    }

    fn has_view_method(source: &str, view: &str) -> bool {
        let call = format!("{view}(");
        source
            .match_indices(&call)
            .any(|(at, _)| Self::is_view_method_at(source, at, view))
    }

    fn is_view_method_at(source: &str, at: usize, view: &str) -> bool {
        let before = source[..at].chars().next_back().unwrap_or(' ');
        let parameters = source[at + view.len()..]
            .split(')')
            .next()
            .unwrap_or_default();
        !(before.is_alphanumeric() || before == '_' || before == '.')
            && parameters.contains(Self::BUILDER_TYPE)
    }

    fn failure(node: &TemplateNode, error: &NativeViewError) -> Failure {
        Failure::one(diagnostic(
            error.code(),
            error.message(),
            Some(String::from(Self::HELP)),
            source_span(&node.source_path, node.range.start, node.range.end),
        ))
    }
}
