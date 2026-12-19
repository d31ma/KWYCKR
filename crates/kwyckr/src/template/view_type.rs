use crate::route_types::Shape;

#[derive(Clone, Debug, Default)]
pub(super) enum ViewType {
    #[default]
    Unknown,
    Service(String),
    Value {
        extension: String,
        shape: Shape,
    },
}

impl ViewType {
    pub(super) fn value(extension: &str, shape: Option<Shape>) -> Self {
        shape.map_or(Self::Unknown, |shape| Self::Value {
            extension: extension.to_owned(),
            shape,
        })
    }

    pub(super) fn item(&self) -> Self {
        let Self::Value { extension, shape } = self else {
            return Self::Unknown;
        };
        Self::value(extension, Self::list_item(shape.inner()))
    }

    fn list_item(shape: &Shape) -> Option<Shape> {
        match shape {
            Shape::List(item) => Some(item.as_ref().clone()),
            _ => None,
        }
    }
}
