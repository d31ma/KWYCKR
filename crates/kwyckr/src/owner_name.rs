#[must_use]
pub fn owner_name(
    language: dyckr::companion_language::CompanionLanguage,
    source: &str,
    source_path: &str,
) -> Option<String> {
    let wanted = dyckr::declared_service::declared_service(source_path, source);
    if language == dyckr::companion_language::CompanionLanguage::Rust {
        dyckr::companion_syntax::block_named(source, "struct", wanted.as_deref())
            .map(|(name, _)| name)
    } else {
        dyckr::companion_syntax::class_body_named(source, wanted.as_deref()).map(|(name, _)| name)
    }
}
