#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&language, source)) = data.split_first() else {
        return;
    };
    let Ok(source) = std::str::from_utf8(source) else {
        return;
    };
    let extensions = ["js", "ts", "kt", "cs", "rs", "swift"];
    let extension = extensions[usize::from(language) % extensions.len()];
    let _ = kwyckr::fuzzing::compile_tac_annotations(source, extension);
});
