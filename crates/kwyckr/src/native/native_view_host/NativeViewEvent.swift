import Foundation

struct NativeViewEvent {
    static let tap = "tap"
    static let pageFunction = "globalThis.__nativeViewEvent"
    let placeholderId: String
    let nodeId: String
    let event: String

    func script() -> String? {
        let fields: [String: Any] = [
            "placeholderId": placeholderId,
            "nodeId": nodeId,
            "event": event,
            "value": NSNull(),
        ]
        let data = try? JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys])
        return data.flatMap(NativeViewEvent.call)
    }

    private static func call(_ data: Data) -> String? {
        String(data: data, encoding: .utf8).map { pageFunction + "(" + $0 + ")" }
    }
}
