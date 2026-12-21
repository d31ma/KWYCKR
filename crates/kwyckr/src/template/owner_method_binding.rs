use super::owner_alias::OwnerAlias;

pub(super) struct OwnerMethodBinding;

impl OwnerMethodBinding {
    const BINDERS: [&'static str; 3] = [".bind(", ".call(", ".apply("];
    const OWNER: &'static str = "this";
    const MEMBER_ACCESS: [char; 2] = ['.', '['];
    const CHAIN_MARKS: &'static str = "_$.)]";
    const CLOSERS: &'static str = ")]";
    const OPENERS: &'static str = "([";

    pub(super) fn binds_owner(code: &str, offset: usize) -> bool {
        let before = code[..offset].trim_end();
        Self::BINDERS
            .iter()
            .find_map(|binder| before.strip_suffix(binder))
            .is_some_and(|callee| Self::owner_callee(code, callee.trim_end()))
    }

    pub(super) fn is_owner_chain(text: &str) -> bool {
        [Self::chain_start(text) == 0, Self::rooted_at_owner(text)] == [true, true]
    }

    pub(super) fn opening_depth(character: char) -> isize {
        -Self::nesting(character)
    }

    fn owner_callee(code: &str, callee: &str) -> bool {
        let chain = &callee[Self::chain_start(callee)..];
        [Self::rooted_at_owner(callee), Self::aliased(code, chain)].contains(&true)
    }

    fn aliased(code: &str, chain: &str) -> bool {
        let plain_name = chain.chars().all(|character| {
            [character.is_alphanumeric(), "_$".contains(character)].contains(&true)
        });
        let candidate = (plain_name & !chain.is_empty()).then_some(chain);
        candidate.is_some_and(|name| OwnerAlias::holds_owner_member(code, name))
    }

    fn rooted_at_owner(callee: &str) -> bool {
        let chain = &callee[Self::chain_start(callee)..];
        chain
            .strip_prefix(Self::OWNER)
            .is_some_and(|member| member.starts_with(Self::MEMBER_ACCESS))
    }

    fn chain_start(callee: &str) -> usize {
        let mut depth = 0_isize;
        let mut start = 0;
        for (index, character) in callee.char_indices().rev() {
            let stop = usize::from(Self::stops(depth, character));
            start = start.max(stop * (index + character.len_utf8()));
            depth += Self::nesting(character);
        }
        start
    }

    fn stops(depth: isize, character: char) -> bool {
        [depth == 0, Self::chained(character)] == [true, false]
    }

    fn chained(character: char) -> bool {
        [
            character.is_alphanumeric(),
            Self::CHAIN_MARKS.contains(character),
        ]
        .contains(&true)
    }

    fn nesting(character: char) -> isize {
        isize::from(Self::CLOSERS.contains(character))
            - isize::from(Self::OPENERS.contains(character))
    }
}
