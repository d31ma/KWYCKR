pub(crate) struct OperatorPath;

impl OperatorPath {
    const PREFIX: &'static str = ".yckr";
    const PREFIX_FOLDER: &'static str = ".yckr/";
    const ENCODED_DOT: &'static str = "%2e";
    const ENCODED_SLASH: &'static str = "%2f";
    const DOT: &'static str = ".";
    const SLASH: &'static str = "/";

    pub(crate) fn is_operator(path: &str) -> bool {
        let plain = Self::plain(path);
        Self::starts_with_prefix(plain.trim_start_matches('/'))
    }

    fn plain(path: &str) -> String {
        path.to_ascii_lowercase()
            .replace(Self::ENCODED_DOT, Self::DOT)
            .replace(Self::ENCODED_SLASH, Self::SLASH)
    }

    fn starts_with_prefix(path: &str) -> bool {
        path == Self::PREFIX || path.starts_with(Self::PREFIX_FOLDER)
    }
}
