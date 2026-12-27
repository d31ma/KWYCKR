use axum::body::Body;
use axum::http::Request;
use yckr_serve::header_names::HeaderNames;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PageVersion {
    sequence: Option<u64>,
    build_id: Option<String>,
}

impl PageVersion {
    const SEPARATOR: char = '-';

    pub(crate) fn of(request: &Request<Body>) -> Self {
        let last_event_id = request.headers().get(HeaderNames::LAST_EVENT_ID);
        last_event_id
            .and_then(|value| value.to_str().ok())
            .map_or_else(Self::default, Self::parse)
    }

    pub(crate) fn event_id(sequence: u64, build_id: Option<&str>) -> String {
        build_id.map_or_else(
            || sequence.to_string(),
            |build_id| format!("{sequence}{}{build_id}", Self::SEPARATOR),
        )
    }

    pub(crate) fn is_older_than(&self, sequence: u64) -> bool {
        self.sequence.is_some_and(|own| own < sequence)
    }

    pub(crate) fn shows(&self, build_id: Option<&str>) -> bool {
        build_id.is_some_and(|build_id| self.build_id.as_deref() == Some(build_id))
    }

    fn parse(event_id: &str) -> Self {
        let (sequence, build_id) = event_id
            .split_once(Self::SEPARATOR)
            .map_or((event_id, None), |(sequence, build_id)| {
                (sequence, Some(String::from(build_id)))
            });
        Self {
            sequence: sequence.parse().ok(),
            build_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PageVersion;

    #[test]
    fn an_event_id_with_a_build_is_read_back() {
        let page = PageVersion::parse(&PageVersion::event_id(7, Some("abc")));
        assert!(page.is_older_than(8));
        assert!(!page.is_older_than(7));
        assert!(page.shows(Some("abc")));
        assert!(!page.shows(Some("abd")));
        assert!(!page.shows(None));
    }

    #[test]
    fn an_event_id_without_a_build_shows_no_known_build() {
        let page = PageVersion::parse(&PageVersion::event_id(7, None));
        assert!(page.is_older_than(8));
        assert!(!page.shows(Some("abc")));
    }

    #[test]
    fn a_page_that_never_connected_is_not_older() {
        assert!(!PageVersion::default().is_older_than(8));
        assert!(!PageVersion::parse("not an id").is_older_than(8));
    }
}
