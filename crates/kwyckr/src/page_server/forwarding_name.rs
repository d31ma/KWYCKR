use axum::http::header::FORWARDED;
use yckr_serve::header_names::HeaderNames;

pub(crate) struct ForwardingName;

impl ForwardingName {
    const PREFIX: &'static str = "x-forwarded-";
    const UNDERSCORE: &'static str = "_";
    const DASH: &'static str = "-";

    pub(crate) fn is_refused(name: &str, trusted: bool) -> bool {
        let dashed = name.replace(Self::UNDERSCORE, Self::DASH);
        let refused = [dashed != name, !trusted].contains(&true);
        [refused, Self::is_forwarding(&dashed)] == [true, true]
    }

    fn is_forwarding(name: &str) -> bool {
        let named = [FORWARDED, HeaderNames::REAL_IP]
            .iter()
            .any(|header| header.as_str() == name);
        [named, name.starts_with(Self::PREFIX)].contains(&true)
    }
}
