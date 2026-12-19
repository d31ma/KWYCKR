@MainActor
final class MacOsPageOwners {
    static let shared = MacOsPageOwners()
    private var owners: [ObjectIdentifier: [String: (route: String, service: String)]] = [:]

    func note(_ page: WKWebView, _ request: [String: Any]) {
        guard let owner = request["owner"] as? String, let route = request["route"] as? String,
              let service = request["service"] as? String else { return }
        switch request["op"] as? String {
        case "init": owners[ObjectIdentifier(page), default: [:]][owner] = (route, service)
        case "dispose": owners[ObjectIdentifier(page)]?.removeValue(forKey: owner)
        default: return
        }
    }

    func release(_ page: WKWebView) -> [String] {
        let released = owners.removeValue(forKey: ObjectIdentifier(page)) ?? [:]
        let kept = Set(owners.values.flatMap { $0.values.map { $0.route } })
        let disposals = released.map { (owner, place) -> [String: String] in
            ["op": "dispose", "route": place.route, "service": place.service, "owner": owner]
        }
        let pages = Set(released.values.map { $0.route }).subtracting(kept).map { (route: String) -> [String: String] in
            ["op": "page-dispose", "route": route]
        }
        return (disposals + pages).compactMap(Self.encoded)
    }

    func forget() {
        owners = [:]
    }

    private static func encoded(_ request: [String: String]) -> String? {
        (try? JSONSerialization.data(withJSONObject: request)).map { (data: Data) -> String in
            String(decoding: data, as: UTF8.self)
        }
    }
}
