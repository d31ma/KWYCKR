use axum::http::header::{CONTENT_LENGTH, TRANSFER_ENCODING};
use axum::http::{HeaderMap, HeaderName};

pub(crate) struct InternalHeaders;

impl InternalHeaders {
    pub(crate) const BACKEND_CALL: &'static str = "x-tachyon-backend-call";
    pub(crate) const STATUS: &'static str = "x-tachyon-status";
    pub(crate) const RESPONSE_PREFIX: &'static str = "x-tachyon-response-";
    pub(crate) const SHARED_PATH: &'static str = "x-tachyon-shared-path";
    pub(crate) const HEADER_LIST: &'static str = "x-tachyon-header-list";
    pub(crate) const FRAMING_PREFIX: &'static str = "x-tachyon-framing-";
    const FRAMING: [HeaderName; 2] = [CONTENT_LENGTH, TRANSFER_ENCODING];

    pub(crate) fn remove_from(headers: &mut HeaderMap) {
        let response_names = Self::response_names(headers);
        headers.remove(Self::BACKEND_CALL);
        headers.remove(Self::STATUS);
        headers.remove(Self::SHARED_PATH);
        headers.remove(Self::HEADER_LIST);
        Self::remove_all(headers, response_names);
    }

    pub(crate) fn remove_from_answer(headers: &mut HeaderMap) {
        headers.remove(Self::HEADER_LIST);
    }

    pub(crate) fn hidden_framing(headers: &mut HeaderMap) -> HeaderMap {
        let mut hidden = HeaderMap::new();
        for name in Self::FRAMING {
            let prefixed = Self::request_name(&name);
            Self::move_values(headers, &name, &mut hidden, &prefixed);
        }
        hidden
    }

    pub(crate) fn restore_framing(headers: &mut HeaderMap) {
        let mut restored = HeaderMap::new();
        for name in Self::FRAMING {
            headers.remove(&name);
            let prefixed = Self::request_name(&name);
            Self::move_values(headers, &prefixed, &mut restored, &name);
        }
        headers.extend(restored);
    }

    fn request_name(name: &HeaderName) -> HeaderName {
        HeaderName::try_from(format!("{}{name}", Self::FRAMING_PREFIX))
            .unwrap_or_else(|_| name.clone())
    }

    fn move_values(
        from: &mut HeaderMap,
        name: &HeaderName,
        to: &mut HeaderMap,
        as_name: &HeaderName,
    ) {
        for value in from.get_all(name) {
            to.append(as_name.clone(), value.clone());
        }
        from.remove(name);
    }

    fn response_names(headers: &HeaderMap) -> Vec<HeaderName> {
        headers
            .keys()
            .filter(|name| Self::is_prefixed(name.as_str()))
            .cloned()
            .collect()
    }

    fn is_prefixed(name: &str) -> bool {
        [Self::RESPONSE_PREFIX, Self::FRAMING_PREFIX]
            .iter()
            .any(|prefix| name.starts_with(prefix))
    }

    fn remove_all(headers: &mut HeaderMap, names: Vec<HeaderName>) {
        for name in names {
            headers.remove(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::InternalHeaders;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn the_internal_headers_go_and_every_other_header_stays() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-tachyon-backend-call",
            HeaderValue::from_static("middleware-before"),
        );
        headers.insert("x-tachyon-status", HeaderValue::from_static("204"));
        headers.insert("x-tachyon-shared-path", HeaderValue::from_static("1"));
        headers.insert("x-tachyon-header-list", HeaderValue::from_static("[]"));
        headers.insert(
            "x-tachyon-framing-content-length",
            HeaderValue::from_static("5"),
        );
        headers.append(
            "x-tachyon-response-x-after",
            HeaderValue::from_static("forged"),
        );
        headers.append(
            "x-tachyon-response-x-after",
            HeaderValue::from_static("again"),
        );
        headers.insert("x-tachyon-request-id", HeaderValue::from_static("kept"));
        headers.insert("accept", HeaderValue::from_static("application/json"));
        InternalHeaders::remove_from(&mut headers);
        let mut names: Vec<&str> = headers.keys().map(axum::http::HeaderName::as_str).collect();
        names.sort_unstable();
        assert_eq!(names, ["accept", "x-tachyon-request-id"]);
    }

    #[test]
    fn hidden_framing_headers_come_back_in_place_of_the_wire_ones() {
        let mut sent = HeaderMap::new();
        sent.insert("content-length", HeaderValue::from_static("5"));
        sent.insert("accept", HeaderValue::from_static("text/html"));
        let hidden = InternalHeaders::hidden_framing(&mut sent);
        assert_eq!(sent.get("content-length"), None);
        let mut arrived = sent;
        arrived.insert("content-length", HeaderValue::from_static("0"));
        arrived.extend(hidden);
        InternalHeaders::restore_framing(&mut arrived);
        assert_eq!(
            arrived.get("content-length"),
            Some(&HeaderValue::from_static("5"))
        );
        assert_eq!(arrived.get("x-tachyon-framing-content-length"), None);
        assert_eq!(arrived.get("transfer-encoding"), None);
        assert_eq!(arrived.len(), 2);
    }
}
