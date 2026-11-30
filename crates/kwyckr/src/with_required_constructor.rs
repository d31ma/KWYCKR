#[must_use]
pub fn with_required_constructor(
    language: dyckr::companion_language::CompanionLanguage,
    source: &str,
    source_path: &str,
    _needs_all: bool,
    constructed: &[(String, String)],
) -> String {
    let source = dyckr::without_bom::without_bom(source);
    let wanted = dyckr::declared_service::declared_service(source_path, source);
    let Some((_name, body)) = dyckr::companion_syntax::class_body_named(source, wanted.as_deref())
    else {
        return source.to_owned();
    };
    let fields = constructed;
    if fields.is_empty() {
        return source.to_owned();
    }
    let constructor = match language {
        dyckr::companion_language::CompanionLanguage::Swift => {
            dyckr::companion_converters::swift_constructor(fields)
        }
        dyckr::companion_language::CompanionLanguage::Kotlin => {
            dyckr::companion_converters::kotlin_constructor(fields)
        }
        dyckr::companion_language::CompanionLanguage::CSharp
        | dyckr::companion_language::CompanionLanguage::CSharpBrowser
        | dyckr::companion_language::CompanionLanguage::Rust => {
            return source.to_owned();
        }
    };
    let body_end = body.as_ptr() as usize - source.as_ptr() as usize + body.len();
    format!(
        "{}{constructor}{}",
        &source[..body_end],
        &source[body_end..]
    )
}
