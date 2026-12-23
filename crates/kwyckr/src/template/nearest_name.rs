pub(super) struct NearestName;

impl NearestName {
    const LETTERS_PER_MISTAKE: usize = 3;

    pub(super) fn find<'a>(written: &str, names: &'a [String]) -> Option<&'a str> {
        Self::same_letters(written, names).or_else(|| Self::fewest_mistakes(written, names))
    }

    pub(super) fn one_mistake<'a>(written: &str, names: &'a [String]) -> Option<&'a str> {
        names
            .iter()
            .find(|name| Self::mistakes(written, name) == 1)
            .map(String::as_str)
    }

    pub(super) fn plain(name: &str) -> String {
        name.replace('_', "").to_lowercase()
    }

    fn same_letters<'a>(written: &str, names: &'a [String]) -> Option<&'a str> {
        let plain = Self::plain(written);
        names
            .iter()
            .find(|name| Self::plain(name) == plain)
            .map(String::as_str)
    }

    fn fewest_mistakes<'a>(written: &str, names: &'a [String]) -> Option<&'a str> {
        let most = written.chars().count() / Self::LETTERS_PER_MISTAKE;
        names
            .iter()
            .map(|name| (Self::mistakes(written, name), name.as_str()))
            .filter(|(mistakes, _)| *mistakes <= most)
            .min()
            .map(|(_, name)| name)
    }

    fn mistakes(left: &str, right: &str) -> usize {
        let right: Vec<char> = right.chars().collect();
        let first_row: Vec<usize> = (0..=right.len()).collect();
        let last_row = left.chars().fold(first_row, |row, letter| {
            Self::next_row(&row, letter, &right)
        });
        last_row.last().copied().unwrap_or_default()
    }

    fn next_row(row: &[usize], letter: char, right: &[char]) -> Vec<usize> {
        let mut next = vec![row[0] + 1];
        for (index, other) in right.iter().enumerate() {
            let changed = row[index] + usize::from(*other != letter);
            let added = next[index] + 1;
            let removed = row[index + 1] + 1;
            next.push(changed.min(added).min(removed));
        }
        next
    }
}
