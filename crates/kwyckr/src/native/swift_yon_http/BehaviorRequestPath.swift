enum BehaviorRequestPath {
    static let keptCharacters = CharacterSet(charactersIn: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~!$&'()*+,;=:@/%")
    static let refusedMarks = "\\?#"
    static let refusedDecodedMarks = "\\/"
    static let moves: Set<String> = [".", ".."]
    static let mostBytes = 2048
    static let firstPrintable: UInt32 = 32
    static let delete: UInt32 = 127

    static func written(_ path: String) -> String? {
        guard path.hasPrefix("/"), !path.hasPrefix("//"), path.utf8.count <= mostBytes, !holds(path, refusedMarks) else { return nil }
        guard path.split(separator: "/", omittingEmptySubsequences: false).allSatisfy({ safePart(String($0)) }) else { return nil }
        return path.addingPercentEncoding(withAllowedCharacters: keptCharacters)
    }

    private static func safePart(_ part: String) -> Bool {
        guard let text = part.removingPercentEncoding else { return false }
        return !moves.contains(text) && !holds(text, refusedDecodedMarks)
    }

    private static func holds(_ text: String, _ refused: String) -> Bool {
        text.unicodeScalars.contains { $0.value < firstPrintable || $0.value == delete || refused.unicodeScalars.contains($0) }
    }
}
