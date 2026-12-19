use std::collections::BTreeMap;
use std::path::Path;
use yckr_core::companion_member::{Member, rust_methods, rust_struct_fields};
use yckr_core::companion_names::camel_case;
use yckr_core::companion_syntax::{block_named, blocks};
use yckr_core::source_mask::masked_source;

pub(super) struct RustViewMembers;

impl RustViewMembers {
    const ATTRIBUTE_START: &'static str = "#[";

    pub(super) fn read(path: &Path, source: &str, class: &str) -> Option<BTreeMap<String, String>> {
        let code = Self::without_attributes(&masked_source(path, source).ok()?);
        let (_, body) = block_named(&code, "struct", Some(class))?;
        let fields = rust_struct_fields(body);
        let methods = Self::methods(&code, class);
        Some(fields.into_iter().chain(methods).map(Self::entry).collect())
    }

    fn methods(code: &str, class: &str) -> Vec<Member> {
        blocks(code, "impl")
            .into_iter()
            .filter(|(header, _)| header.trim() == class)
            .flat_map(|(_, body)| rust_methods(body))
            .map(|(method, _)| method)
            .collect()
    }

    fn entry(member: Member) -> (String, String) {
        let kind = member.declared_type.unwrap_or_default();
        (camel_case(&member.name), kind)
    }

    fn without_attributes(code: &str) -> String {
        let mut output = String::with_capacity(code.len());
        let mut rest = code;
        while let Some(start) = rest.find(Self::ATTRIBUTE_START) {
            output.push_str(&rest[..start]);
            rest = &rest[start + Self::attribute_length(&rest[start..])..];
        }
        output.push_str(rest);
        output
    }

    fn attribute_length(text: &str) -> usize {
        let mut depth = 0_usize;
        for (at, letter) in text.char_indices() {
            depth = Self::depth_after(depth, letter);
            if letter == ']' && depth == 0 {
                return at + 1;
            }
        }
        text.len()
    }

    fn depth_after(depth: usize, letter: char) -> usize {
        match letter {
            '[' => depth + 1,
            ']' => depth.saturating_sub(1),
            _ => depth,
        }
    }
}
