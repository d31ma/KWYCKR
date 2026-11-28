use axum::http::header::HeaderName;

pub(crate) struct HeaderNames;

impl HeaderNames {
    pub(crate) const CONTENT_SECURITY_POLICY: HeaderName =
        HeaderName::from_static("content-security-policy");
    pub(crate) const LAST_EVENT_ID: HeaderName = HeaderName::from_static("last-event-id");
    pub(crate) const X_FRAME_OPTIONS: HeaderName = HeaderName::from_static("x-frame-options");
    pub(crate) const REQUEST_ID: HeaderName = HeaderName::from_static("x-tachyon-request-id");
}
