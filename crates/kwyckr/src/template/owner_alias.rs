use super::owner_method_binding::OwnerMethodBinding;

pub(super) struct OwnerAlias;

impl OwnerAlias {
    const BOUND_USES: [&'static str; 3] = [".bind(this", ".call(this", ".apply(this"];
    const BOUND_ENDS: [char; 2] = [')', ','];
    const LIST_METHODS: [&'static str; 7] = [
        "map", "forEach", "filter", "some", "every", "find", "flatMap",
    ];
    const CONSTANT: &'static str = "const ";
    const STATEMENT_END: [char; 3] = [';', '\n', '}'];

    pub(super) fn holds_owner_member(code: &str, name: &str) -> bool {
        let compact = Self::compact(code);
        let uses = Self::token_offsets(&compact, name);
        Self::all_uses_safe(&compact, name, &uses)
    }

    fn all_uses_safe(compact: &str, name: &str, uses: &[usize]) -> bool {
        let declared = uses
            .iter()
            .filter(|offset| Self::is_declaration(compact, name, **offset))
            .count();
        let bound = uses
            .iter()
            .filter(|offset| Self::is_bound_use(compact, name, **offset))
            .count();
        [declared > 0, declared + bound == uses.len()] == [true, true]
    }

    fn is_bound_use(compact: &str, name: &str, offset: usize) -> bool {
        let tail = &compact[offset + name.len()..];
        Self::BOUND_USES
            .iter()
            .filter_map(|binder| tail.strip_prefix(binder))
            .any(|rest| rest.starts_with(Self::BOUND_ENDS))
    }

    fn is_declaration(compact: &str, name: &str, offset: usize) -> bool {
        let before = &compact[..offset];
        let after = &compact[offset + name.len()..];
        [
            Self::constant_of_member(before, after),
            Self::listed_member_parameter(before, after),
        ]
        .contains(&true)
    }

    fn constant_of_member(before: &str, after: &str) -> bool {
        let value = after
            .strip_prefix('=')
            .filter(|_| before.ends_with(Self::CONSTANT))
            .map(|rest| rest.split(Self::STATEMENT_END).next().unwrap_or_default());
        value.is_some_and(OwnerMethodBinding::is_owner_chain)
    }

    fn listed_member_parameter(before: &str, after: &str) -> bool {
        let opening = before
            .strip_suffix("((")
            .filter(|_| after.starts_with(")=>"))
            .or_else(|| before.strip_suffix('(').filter(|_| after.starts_with("=>")));
        opening
            .and_then(Self::list_receiver)
            .is_some_and(Self::owner_members_only)
    }

    fn list_receiver(opening: &str) -> Option<&str> {
        Self::LIST_METHODS
            .iter()
            .find_map(|method| opening.strip_suffix(method))
            .and_then(|receiver| receiver.strip_suffix("]."))
            .map(|receiver| &receiver[Self::list_start(receiver)..])
    }

    fn list_start(receiver: &str) -> usize {
        let mut depth = 0_isize;
        let mut start = 0;
        for (index, character) in receiver.char_indices().rev() {
            depth += isize::from(character == ']') - isize::from(character == '[');
            start = start.max(usize::from(depth < 0) * (index + 1));
        }
        start
    }

    fn owner_members_only(items: &str) -> bool {
        let elements = Self::top_level_elements(items);
        elements
            .iter()
            .all(|item| OwnerMethodBinding::is_owner_chain(item))
    }

    fn top_level_elements(items: &str) -> Vec<&str> {
        let mut depth = 0_isize;
        let mut start = 0;
        let mut elements = Vec::new();
        for (index, character) in items.char_indices() {
            depth += OwnerMethodBinding::opening_depth(character);
            Self::split_at_comma(items, (index, character, depth), &mut start, &mut elements);
        }
        elements.push(&items[start..]);
        elements
    }

    fn split_at_comma<'a>(
        items: &'a str,
        place: (usize, char, isize),
        start: &mut usize,
        elements: &mut Vec<&'a str>,
    ) {
        if [place.1 == ',', place.2 == 0] != [true, true] {
            return;
        }
        elements.push(&items[*start..place.0]);
        *start = place.0 + 1;
    }

    fn token_offsets(compact: &str, name: &str) -> Vec<usize> {
        compact
            .match_indices(name)
            .map(|(offset, _)| offset)
            .filter(|offset| Self::whole_token(compact, name, *offset))
            .collect()
    }

    fn whole_token(compact: &str, name: &str, offset: usize) -> bool {
        let before = compact[..offset].chars().next_back();
        let after = compact[offset + name.len()..].chars().next();
        let joined = [before, after]
            .into_iter()
            .flatten()
            .any(Self::identifier_character);
        let member = before == Some('.');
        [joined, member] == [false, false]
    }

    fn compact(code: &str) -> String {
        let mut compact = String::with_capacity(code.len());
        let mut pending_space = false;
        for character in code.chars() {
            pending_space = Self::push_character(&mut compact, character, pending_space);
        }
        compact
    }

    fn push_character(compact: &mut String, character: char, pending_space: bool) -> bool {
        if character.is_whitespace() {
            return true;
        }
        let between_words = [
            pending_space,
            compact
                .chars()
                .next_back()
                .is_some_and(Self::identifier_character),
            Self::identifier_character(character),
        ];
        compact.push_str(&" ".repeat(usize::from(between_words == [true; 3])));
        compact.push(character);
        false
    }

    fn identifier_character(character: char) -> bool {
        character.is_alphanumeric() || ['_', '$'].contains(&character)
    }
}
