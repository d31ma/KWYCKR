use super::file_framing::FileFraming;
use axum::http::{HeaderMap, HeaderValue};
use yckr_core::safety::DeclaredHosts;

struct FramingCase;

impl FramingCase {
    const STORE: &'static str = "documents";
    const OTHER_STORE: &'static str = "pictures";
    const SETTING: &'static str = "tac.frames.files";
    const DISPOSITION: &'static str = "content-disposition";
    const FRAME_OPTIONS: &'static str = "x-frame-options";
    const POLICY: &'static str = "content-security-policy";
    const INLINE: &'static str = "inline; filename=\"report.pdf\"";
    const ATTACHMENT: &'static str = "attachment; filename=\"report.pdf\"";

    fn framing() -> FileFraming {
        FileFraming::new(
            vec![String::from(Self::STORE)],
            &DeclaredHosts::named(&[], Self::SETTING),
        )
    }

    fn answer(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(*name, HeaderValue::from_static(value));
        }
        headers
    }

    fn applied(store: Option<&str>, pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = Self::answer(pairs);
        Self::framing().apply(store, &mut headers);
        headers
    }

    fn value(headers: &HeaderMap, name: &str) -> String {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(String::from)
            .unwrap_or_default()
    }
}

#[test]
fn a_listed_inline_file_answer_is_framed_by_the_same_origin_only() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[(FramingCase::DISPOSITION, FramingCase::INLINE)],
    );
    assert_eq!(
        FramingCase::value(&headers, FramingCase::FRAME_OPTIONS),
        "SAMEORIGIN"
    );
    let policy = FramingCase::value(&headers, FramingCase::POLICY);
    assert!(policy.contains("frame-ancestors 'self'"), "{policy}");
    assert!(!policy.contains("frame-ancestors 'none'"), "{policy}");
    assert!(policy.contains("default-src 'self'"), "{policy}");
}

#[test]
fn an_attachment_is_not_framed() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[(FramingCase::DISPOSITION, FramingCase::ATTACHMENT)],
    );
    assert!(headers.get(FramingCase::FRAME_OPTIONS).is_none());
    assert!(headers.get(FramingCase::POLICY).is_none());
}

#[test]
fn an_answer_without_a_disposition_is_not_framed() {
    let headers = FramingCase::applied(Some(FramingCase::STORE), &[]);
    assert!(headers.get(FramingCase::FRAME_OPTIONS).is_none());
}

#[test]
fn an_unlisted_store_is_not_framed() {
    let headers = FramingCase::applied(
        Some(FramingCase::OTHER_STORE),
        &[(FramingCase::DISPOSITION, FramingCase::INLINE)],
    );
    assert!(headers.get(FramingCase::FRAME_OPTIONS).is_none());
}

#[test]
fn a_route_without_a_file_answer_is_not_framed() {
    let headers = FramingCase::applied(None, &[(FramingCase::DISPOSITION, FramingCase::INLINE)]);
    assert!(headers.get(FramingCase::FRAME_OPTIONS).is_none());
}

#[test]
fn a_backend_deny_wins() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[
            (FramingCase::DISPOSITION, FramingCase::INLINE),
            (FramingCase::FRAME_OPTIONS, "DENY"),
        ],
    );
    assert_eq!(
        FramingCase::value(&headers, FramingCase::FRAME_OPTIONS),
        "DENY"
    );
    assert!(headers.get(FramingCase::POLICY).is_none());
}

#[test]
fn a_backend_frame_ancestors_rule_wins() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[
            (FramingCase::DISPOSITION, FramingCase::INLINE),
            (
                FramingCase::POLICY,
                "default-src 'none'; frame-ancestors 'none'",
            ),
        ],
    );
    assert!(headers.get(FramingCase::FRAME_OPTIONS).is_none());
    assert_eq!(
        FramingCase::value(&headers, FramingCase::POLICY),
        "default-src 'none'; frame-ancestors 'none'"
    );
}

#[test]
fn a_backend_policy_without_frame_ancestors_keeps_its_rules() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[
            (FramingCase::DISPOSITION, FramingCase::INLINE),
            (FramingCase::POLICY, "sandbox"),
        ],
    );
    assert_eq!(
        FramingCase::value(&headers, FramingCase::FRAME_OPTIONS),
        "SAMEORIGIN"
    );
    assert_eq!(
        FramingCase::value(&headers, FramingCase::POLICY),
        "sandbox; frame-ancestors 'self'"
    );
}

#[test]
fn a_backend_same_origin_option_is_kept() {
    let headers = FramingCase::applied(
        Some(FramingCase::STORE),
        &[
            (FramingCase::DISPOSITION, FramingCase::INLINE),
            (FramingCase::FRAME_OPTIONS, "SAMEORIGIN"),
        ],
    );
    assert_eq!(
        FramingCase::value(&headers, FramingCase::FRAME_OPTIONS),
        "SAMEORIGIN"
    );
    let policy = FramingCase::value(&headers, FramingCase::POLICY);
    assert!(policy.contains("frame-ancestors 'self'"), "{policy}");
}
