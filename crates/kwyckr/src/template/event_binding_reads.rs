use super::Expression;
use super::model::{EventArgument, EventBinding};

pub(super) struct EventBindingReads<'a> {
    pub(super) paths: Vec<&'a str>,
    pub(super) expressions: Vec<&'a Expression>,
}

impl<'a> EventBindingReads<'a> {
    pub(super) fn of(binding: &'a EventBinding) -> Self {
        let target = binding.assign.iter().map(|assign| assign.target.as_str());
        Self {
            paths: std::iter::once(binding.handler.as_str())
                .chain(target)
                .collect(),
            expressions: binding
                .arguments
                .iter()
                .filter_map(Self::expression)
                .collect(),
        }
    }

    fn expression(argument: &EventArgument) -> Option<&Expression> {
        match argument {
            EventArgument::Scope(expression) => Some(expression),
            EventArgument::Literal(_) | EventArgument::EventPath(_) => None,
        }
    }
}
