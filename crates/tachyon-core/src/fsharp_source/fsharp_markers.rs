use super::{FsharpLexer, FsharpType};
use crate::annotation_rules::AnnotationRules;
use std::ops::Range;

pub(crate) struct FsharpMarkers;

impl FsharpMarkers {
    const OPEN: &'static str = "[<";
    const CLOSE: &'static str = ">]";

    pub(crate) fn strip(source: &str) -> String {
        let code = FsharpLexer::code_mask(source).code;
        Self::without_groups(source, dyckr::fsharp_markers::groups(source, &code))
    }

    fn without_groups(source: &str, groups: Vec<Range<usize>>) -> String {
        let mut stripped = source.to_owned();
        for group in groups.into_iter().rev() {
            let replacement = Self::kept(&source[group.clone()]);
            stripped.replace_range(group, &replacement);
        }
        stripped
    }



    fn kept(group: &str) -> String {
        let inside = &group[dyckr::fsharp_markers::OPEN.len()..group.len() - dyckr::fsharp_markers::CLOSE.len()];
        let kept: Vec<&str> = FsharpType::split_top_level(inside, ";")
            .into_iter()
            .filter(|item| !Self::is_tachyon(item))
            .collect();
        let written = dyckr::fsharp_markers::written(&kept);
        format!("{written:<width$}", width = group.len())
    }


    fn is_tachyon(item: &str) -> bool {
        AnnotationRules::find(dyckr::fsharp_markers::is_tachyon_name(item)).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::FsharpMarkers;

    #[test]
    fn tachyon_attributes_are_blanked_and_others_stay() {
        let source = "[<Service>]\ntype A() =\n    [<GetRoute; Obsolete>]\n    member this.Get([<FromBody>] order: Order) = \"[<Service>]\"\n";
        let stripped = FsharpMarkers::strip(source);
        assert_eq!(
            stripped,
            "           \ntype A() =\n    [<Obsolete>]          \n    member this.Get(             order: Order) = \"[<Service>]\"\n"
        );
    }
}
