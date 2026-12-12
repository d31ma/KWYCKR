use super::NativeViewError;

#[test]
fn unknown_service_has_its_own_code() {
    let error = NativeViewError::UnknownService {
        component: "counter".to_owned(),
        service: "basket".to_owned(),
    };
    assert_eq!(String::from(error.code()), "KW1412");
}

#[test]
fn unknown_view_method_has_its_own_code() {
    let error = NativeViewError::UnknownViewMethod {
        service: "basket".to_owned(),
        method: "summary".to_owned(),
    };
    assert_eq!(String::from(error.code()), "KW1413");
}

#[test]
fn missing_web_content_has_its_own_code() {
    let error = NativeViewError::MissingWebContent {
        component: "counter".to_owned(),
    };
    assert_eq!(String::from(error.code()), "KW1414");
}

#[test]
fn invalid_document_has_its_own_code() {
    let error = NativeViewError::InvalidDocument {
        reason: "bad".to_owned(),
    };
    assert_eq!(String::from(error.code()), "KW1415");
}

#[test]
fn unknown_event_method_has_its_own_code() {
    let error = NativeViewError::UnknownEventMethod {
        node: "add".to_owned(),
        method: "remove".to_owned(),
    };
    assert_eq!(String::from(error.code()), "KW1416");
}
