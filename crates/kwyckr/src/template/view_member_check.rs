use super::event_binding_reads::EventBindingReads;
use super::view_expression_check::ViewExpressionCheck;
use super::view_place::ViewPlace;
use super::view_scope::ViewScope;
use super::view_type::ViewType;
use super::{
    AttributeValue, ComponentDefinition, ComponentRegistry, Expression, ServiceRegistry,
    TemplateAttribute, TemplateNode, TemplateNodeKind, TemplateProgram, TextPart,
};
use crate::Failure;
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) struct ViewMemberCheck<'a> {
    components: &'a ComponentRegistry,
    expressions: ViewExpressionCheck<'a>,
}

impl<'a> ViewMemberCheck<'a> {
    pub(crate) fn page(
        components: &'a ComponentRegistry,
        services: &'a ServiceRegistry,
        program: &TemplateProgram,
    ) -> Result<(), Failure> {
        Self::run(components, services, program, &ViewScope::default())
    }

    pub(crate) fn exported(
        components: &'a ComponentRegistry,
        services: &'a ServiceRegistry,
        component: &ComponentDefinition,
    ) -> Result<(), Failure> {
        Self::run(
            components,
            services,
            component.program(),
            &ViewScope::exported(),
        )
    }

    fn run(
        components: &'a ComponentRegistry,
        services: &'a ServiceRegistry,
        program: &TemplateProgram,
        scope: &ViewScope,
    ) -> Result<(), Failure> {
        let mut check = Self {
            components,
            expressions: ViewExpressionCheck::new(services),
        };
        check.nodes(program, &program.nodes, scope);
        let found = check.expressions.into_found();
        (!found.is_empty())
            .then(|| Failure::new(found))
            .map_or(Ok(()), Err)
    }

    fn nodes(&mut self, program: &TemplateProgram, nodes: &[TemplateNode], scope: &ViewScope) {
        for node in nodes {
            self.node(program, node, scope);
        }
    }

    fn node(&mut self, program: &TemplateProgram, node: &TemplateNode, scope: &ViewScope) {
        let place = ViewPlace {
            program,
            range: node.range,
        };
        let inner = self.own_reads(node, scope, &place);
        let children = node.kind.children().unwrap_or_default();
        self.nodes(program, children, inner.as_ref().unwrap_or(scope));
    }

    fn own_reads(
        &mut self,
        node: &TemplateNode,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) -> Option<ViewScope> {
        match &node.kind {
            TemplateNodeKind::Element { attributes, .. } => {
                self.attributes(attributes, scope, place);
                None
            }
            TemplateNodeKind::Component {
                name, properties, ..
            } => {
                self.component(name, properties, scope, place);
                None
            }
            TemplateNodeKind::Text(parts) => {
                self.text(parts, scope, place);
                None
            }
            TemplateNodeKind::Conditional { condition, .. } => {
                self.expressions(condition.iter(), scope, place);
                None
            }
            TemplateNodeKind::Switch { value, .. } => {
                self.expressions([value], scope, place);
                None
            }
            TemplateNodeKind::Case { when, .. } => {
                self.expressions(when.iter(), scope, place);
                None
            }
            TemplateNodeKind::Iteration {
                binding, iterable, ..
            } => {
                let item = self.expression(iterable, scope, place).item();
                Some(scope.with_loop(binding, item))
            }
            TemplateNodeKind::CountedIteration {
                binding,
                from,
                to,
                step,
                ..
            } => {
                self.expressions([from, to, step], scope, place);
                Some(scope.with_loop(binding, ViewType::Unknown))
            }
            TemplateNodeKind::Comment(_) | TemplateNodeKind::Slot(_) | TemplateNodeKind::Outlet => {
                None
            }
        }
    }

    fn expressions<'b>(
        &mut self,
        expressions: impl IntoIterator<Item = &'b Expression>,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) {
        for expression in expressions {
            self.expression(expression, scope, place);
        }
    }

    fn expression(
        &mut self,
        expression: &Expression,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) -> ViewType {
        let value: Value = serde_json::from_str(&expression.to_client_json()).unwrap_or_default();
        self.expressions.read(&value, scope, place)
    }

    fn text(&mut self, parts: &[TextPart], scope: &ViewScope, place: &ViewPlace<'_>) {
        for part in parts {
            if let TextPart::Interpolation(expression, range) = part {
                let place = ViewPlace {
                    range: *range,
                    ..*place
                };
                self.expression(expression, scope, &place);
            }
        }
    }

    fn attributes(
        &mut self,
        attributes: &BTreeMap<String, TemplateAttribute>,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) -> BTreeMap<String, ViewType> {
        attributes
            .iter()
            .map(|(name, attribute)| (name.clone(), self.attribute(attribute, scope, place)))
            .collect()
    }

    fn attribute(
        &mut self,
        attribute: &TemplateAttribute,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) -> ViewType {
        let place = ViewPlace {
            range: attribute.range,
            ..*place
        };
        match &attribute.value {
            AttributeValue::Dynamic(expression) => self.expression(expression, scope, &place),
            AttributeValue::Event(binding) => {
                self.event(&EventBindingReads::of(binding), scope, &place);
                ViewType::Unknown
            }
            AttributeValue::Static(_) | AttributeValue::Control(_) => ViewType::Unknown,
        }
    }

    fn event(&mut self, reads: &EventBindingReads<'_>, scope: &ViewScope, place: &ViewPlace<'_>) {
        for path in &reads.paths {
            self.expressions.read_owner_path(path, scope, place);
        }
        self.expressions(reads.expressions.iter().copied(), scope, place);
    }

    fn component(
        &mut self,
        name: &str,
        properties: &BTreeMap<String, TemplateAttribute>,
        scope: &ViewScope,
        place: &ViewPlace<'_>,
    ) {
        let passed = self.attributes(properties, scope, place);
        let components = self.components;
        components.get(name).into_iter().for_each(|component| {
            let program = component.program();
            self.nodes(
                program,
                &program.nodes,
                &ViewScope::component(passed.clone()),
            );
        });
    }
}
