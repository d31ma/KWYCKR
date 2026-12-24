use super::css_token::CssToken;
use std::ops::Range;

pub(super) struct UnreachedSelector {
    pub(super) place: Range<usize>,
    pub(super) reaching: Option<String>,
}

impl UnreachedSelector {
    const PAGE_ELEMENTS: [&'static str; 2] = ["html", "body"];
    const PAGE_ROOT: &'static str = "root";
    const COMPONENT: &'static str = "scope";
    const NESTING: char = '&';
    const COLON: &'static str = ":";
    const COMBINATORS: [char; 3] = ['>', '+', '~'];

    pub(super) fn read(source: &str, selector: &[CssToken<'_>]) -> Option<Self> {
        let place = selector.first()?.start..selector.last()?.end;
        let unreached = Self::starts_at_page_root(selector) && !Self::names_component(selector);
        unreached.then(|| Self {
            reaching: Self::reaching(source, selector),
            place,
        })
    }

    fn starts_at_page_root(selector: &[CssToken<'_>]) -> bool {
        let first = Self::name(selector[0].text);
        let element = Self::PAGE_ELEMENTS
            .iter()
            .any(|page| page.eq_ignore_ascii_case(first));
        element || Self::is_pseudo_class(selector, Self::PAGE_ROOT)
    }

    fn names_component(selector: &[CssToken<'_>]) -> bool {
        (0..selector.len()).any(|at| {
            selector[at].text.contains(Self::NESTING)
                || Self::is_pseudo_class(&selector[at..], Self::COMPONENT)
        })
    }

    fn is_pseudo_class(tokens: &[CssToken<'_>], name: &str) -> bool {
        let colon = tokens
            .first()
            .is_some_and(|token| token.text == Self::COLON);
        let named = tokens
            .get(1)
            .is_some_and(|token| Self::name(token.text).eq_ignore_ascii_case(name));
        [colon, named] == [true, true]
    }

    fn name(text: &str) -> &str {
        let end = text.find(|letter| !Self::is_name_letter(letter));
        &text[..end.unwrap_or(text.len())]
    }

    fn is_name_letter(letter: char) -> bool {
        letter.is_alphanumeric() || ['-', '_'].contains(&letter)
    }

    fn reaching(source: &str, selector: &[CssToken<'_>]) -> Option<String> {
        let next = Self::second_part(selector)?;
        let combinator = next[0].text.starts_with(Self::COMBINATORS);
        let last = next.last()?.end;
        (![combinator, Self::starts_at_page_root(next)].contains(&true)).then(|| {
            let page = source[selector[0].start..next[0].start].trim_end();
            format!("{page} :scope {}", &source[next[0].start..last])
        })
    }

    fn second_part<'t>(selector: &'t [CssToken<'t>]) -> Option<&'t [CssToken<'t>]> {
        let mut depth = 0_usize;
        for (at, pair) in selector.windows(2).enumerate() {
            depth = Self::depth_after(pair[0].text, depth);
            if depth == 0 && pair[1].start > pair[0].end {
                return Some(&selector[at + 1..]);
            }
        }
        None
    }

    fn depth_after(text: &str, depth: usize) -> usize {
        match text {
            "(" | "[" => depth + 1,
            ")" | "]" => depth.saturating_sub(1),
            _ => depth,
        }
    }

    pub(super) fn split<'t>(header: &'t [CssToken<'t>]) -> Vec<&'t [CssToken<'t>]> {
        let mut depth = 0_usize;
        header
            .split(|token| {
                depth = Self::depth_after(token.text, depth);
                [depth == 0, token.text == ","] == [true, true]
            })
            .filter(|selector| !selector.is_empty())
            .collect()
    }
}
