#[cfg(not(target_arch = "wasm32"))]
struct BehaviorRequestPath;

#[cfg(not(target_arch = "wasm32"))]
impl BehaviorRequestPath {
    const KEPT_MARKS: &'static str = "-._~!$&'()*+,;=:@/%";
    const REFUSED_MARKS: &'static str = "\\?#";
    const REFUSED_DECODED_MARKS: &'static str = "\\/";
    const MOVES: [&'static str; 2] = [".", ".."];
    const ESCAPE: char = '%';
    const ESCAPE_LENGTH: usize = 2;
    const HEXADECIMAL: u32 = 16;
    const MOST_BYTES: usize = 2048;

    fn written(path: &str) -> Option<String> {
        let rooted = [path.starts_with('/'), !path.starts_with("//")] == [true, true];
        let checks = [
            rooted,
            path.len() <= Self::MOST_BYTES,
            !Self::holds(path, Self::REFUSED_MARKS),
            path.split('/').all(Self::safe_part),
        ];
        (checks == [true; 4]).then(|| path.bytes().map(Self::written_byte).collect())
    }

    fn holds(text: &str, refused: &str) -> bool {
        text.chars()
            .any(|mark| mark.is_ascii_control() | refused.contains(mark))
    }

    fn safe_part(part: &str) -> bool {
        Self::decoded(part).is_some_and(|text| {
            let moves = Self::MOVES.contains(&text.as_str());
            [moves, Self::holds(&text, Self::REFUSED_DECODED_MARKS)] == [false, false]
        })
    }

    fn decoded(part: &str) -> Option<String> {
        let mut pieces = part.split(Self::ESCAPE);
        let mut bytes = pieces.next()?.as_bytes().to_vec();
        for piece in pieces {
            bytes.push(Self::escaped_byte(piece.get(..Self::ESCAPE_LENGTH)?)?);
            bytes.extend_from_slice(piece.get(Self::ESCAPE_LENGTH..)?.as_bytes());
        }
        String::from_utf8(bytes).ok()
    }

    fn escaped_byte(digits: &str) -> Option<u8> {
        digits
            .bytes()
            .all(|digit| digit.is_ascii_hexdigit())
            .then(|| u8::from_str_radix(digits, Self::HEXADECIMAL).ok())
            .flatten()
    }

    fn written_byte(byte: u8) -> String {
        let kept = byte.is_ascii_alphanumeric() | Self::KEPT_MARKS.as_bytes().contains(&byte);
        [format!("%{byte:02X}"), String::from(char::from(byte))][usize::from(kept)].clone()
    }
}
