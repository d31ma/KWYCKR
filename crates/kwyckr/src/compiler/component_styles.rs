use super::component_style_boundary::ComponentStyleBoundary;
use super::component_style_imports::ComponentStyleImports;
use crate::Failure;
use crate::KwyckrCode;
use crate::template::{ComponentDefinition, ComponentRegistry};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::portable_path::PortablePath;

#[derive(Default)]
pub(super) struct ComponentStyles {
    pub(super) bundle: String,
    pub(super) shared: BTreeMap<String, String>,
}

impl ComponentStyles {
    const MAX_STYLE_BYTES: usize = 1_048_576;

    pub(super) fn collect(
        components: &ComponentRegistry,
        snapshot: &Path,
    ) -> Result<Self, Failure> {
        let mut bundle = String::new();
        let mut imports = ComponentStyleImports::new(snapshot);
        components
            .names()
            .iter()
            .try_for_each(|name| Self::add_style(components, name, &mut imports, &mut bundle))?;
        Ok(Self {
            bundle,
            shared: imports.into_shared(),
        })
    }

    fn add_style(
        components: &ComponentRegistry,
        name: &str,
        imports: &mut ComponentStyleImports<'_>,
        bundle: &mut String,
    ) -> Result<(), Failure> {
        let component = components.get(name);
        let scoped =
            component.map_or(Ok(None), |component| Self::scoped(name, component, imports))?;
        bundle.push_str(&scoped.unwrap_or_default());
        Ok(())
    }

    fn scoped(
        name: &str,
        component: &ComponentDefinition,
        imports: &mut ComponentStyleImports<'_>,
    ) -> Result<Option<String>, Failure> {
        let view = Path::new(&component.program().source_path);
        component
            .style_path()
            .map(|style| {
                let source_path = PortablePath::of(&view.with_file_name(Self::file_name(style)));
                Self::scoped_style(name, style, &source_path, imports)
            })
            .transpose()
    }

    fn file_name(style: &Path) -> &OsStr {
        style.file_name().unwrap_or_default()
    }

    fn scoped_style(
        name: &str,
        style: &Path,
        source_path: &str,
        imports: &mut ComponentStyleImports<'_>,
    ) -> Result<String, Failure> {
        let source = Self::read(name, style, source_path)?;
        ComponentStyleBoundary::validate(source_path, &source)?;
        let source = imports.expand(source_path, &source)?;
        Ok(format!(
            "@scope ({}[{}=\"{name}\"]) to ({}[{}]) {{\n{}\n}}\n",
            ComponentRegistry::CONTAINER_TAG,
            ComponentRegistry::SCOPE_ATTRIBUTE,
            ComponentRegistry::CONTAINER_TAG,
            ComponentRegistry::SCOPE_ATTRIBUTE,
            source.trim_end()
        ))
    }

    fn read(name: &str, style: &Path, source_path: &str) -> Result<String, Failure> {
        let source = fs::read_to_string(style).map_err(|error| {
            Failure::one(diagnostic(
                KwyckrCode::from_number(1403),
                format!("Cannot read component stylesheet for '{name}': {error}"),
                Some(String::from(
                    "Check the stylesheet's permissions and encoding.",
                )),
                source_span(source_path, 0, 0),
            ))
        })?;
        if source.len() > Self::MAX_STYLE_BYTES {
            return Err(Failure::one(diagnostic(
                KwyckrCode::from_number(1403),
                format!("Component stylesheet for '{name}' exceeds the 1 MiB limit."),
                Some(String::from("Split the component or trim its stylesheet.")),
                source_span(source_path, 0, 0),
            )));
        }
        Ok(source)
    }
}
