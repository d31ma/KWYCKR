import Foundation

enum NativeViewMessages {
    static let operationPrefix = "view."
    static let registryText = "__NATIVE_VIEW_KEYS__"
    static let allowedKeys = NativeViewMessages.readKeys(registryText)
    static let longestIdentifier = 256
    static let acceptedAnswer = "{\"ok\":true}"
    static let refusedLogFormat = "Native view message refused: %@"

    static func handles(_ capability: String) -> Bool {
        capability.hasPrefix(operationPrefix)
    }

    static func allowed(_ key: String) -> Bool {
        allowedKeys.contains(key)
    }

    static func validIdentifier(_ identifier: String) -> Bool {
        (1...longestIdentifier).contains(identifier.utf8.count)
    }

    static func decode<Value: Decodable>(_ type: Value.Type, _ payload: String) -> Value? {
        checkedData(payload).flatMap { decoded(type, $0) }
    }

    static func accepted() -> String {
        acceptedAnswer
    }

    static func refused(_ reason: String) -> String {
        NSLog(refusedLogFormat, reason)
        return "{\"ok\":false,\"error\":\"" + reason + "\"}"
    }

    private static func checkedData(_ payload: String) -> Data? {
        tachyonParseJSONRequest(payload).map { _ in Data(payload.utf8) }
    }

    private static func decoded<Value: Decodable>(_ type: Value.Type, _ data: Data) -> Value? {
        try? JSONDecoder().decode(type, from: data)
    }

    private static func readKeys(_ text: String) -> Set<String> {
        let keys = try? JSONDecoder().decode([String].self, from: Data(text.utf8))
        return Set(keys ?? [])
    }
}
