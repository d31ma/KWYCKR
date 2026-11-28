use axum::http::{HeaderMap, HeaderName};

pub(crate) struct InternalHeaders;

impl InternalHeaders {
    pub(crate) const BACKEND_CALL: &'static str = "x-tachyon-backend-call";
    pub(crate) const STATUS: &'static str = "x-tachyon-status";
    pub(crate) const RESPONSE_PREFIX: &'static str = "x-tachyon-response-";

    pub(crate) fn remove_from(headers: &mut HeaderMap) {
        let response_names = Self::response_names(headers);
        headers.remove(Self::BACKEND_CALL);
        headers.remove(Self::STATUS);
        Self::remove_all(headers, response_names);
    }

    fn response_names(headers: &HeaderMap) -> Vec<HeaderName> {
        headers
            .keys()
            .filter(|name| name.as_str().starts_with(Self::RESPONSE_PREFIX))
            .cloned()
            .collect()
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
}
