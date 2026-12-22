@MainActor
enum MacOsTrayCalls {
    static var trays: [MacOsTray] = []
    static var showsItem: Bool { trays.contains { (tray: MacOsTray) -> Bool in tray.isVisible } }

    static func handles(_ capability: String) -> Bool {
        capability.hasPrefix("tray.")
    }

    static func answer(_ capability: String, _ payload: String) -> String {
        guard !trays.isEmpty else { return "{\"error\":\"undeclared\"}" }
        guard let request = kwyckrParseJSONRequest(payload), let value = request["value"] as? String else {
            return "{\"error\":\"unsupported\"}"
        }
        guard let id = request["id"] as? String else {
            return trays.count == 1 ? change(trays[0], capability, value, request["runs"] as? String) : "{\"error\":\"unnamed\"}"
        }
        guard let tray = trays.first(where: { (tray: MacOsTray) -> Bool in tray.id == id }) else {
            return "{\"error\":\"unknown\"}"
        }
        return change(tray, capability, value, request["runs"] as? String)
    }

    private static func change(_ tray: MacOsTray, _ capability: String, _ value: String, _ runs: String?) -> String {
        switch capability {
        case "tray.title": tray.setTitle(value)
        case "tray.runs": return tray.setRuns(value, runs ?? "") ? "{\"ok\":true}" : "{\"error\":\"unsupported\"}"
        case "tray.width": tray.setWidth(value)
        case "tray.tooltip": tray.setTooltip(value)
        case "tray.icon": return tray.setIcon(value) ? "{\"ok\":true}" : "{\"error\":\"icon\"}"
        case "tray.visible": tray.setVisible(value == "true")
        default: return "{\"error\":\"unsupported\"}"
        }
        return "{\"ok\":true}"
    }
}
