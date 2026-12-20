@MainActor
enum MacOsTrayCalls {
    static weak var tray: MacOsTray?

    static func handles(_ capability: String) -> Bool {
        capability.hasPrefix("tray.")
    }

    static func answer(_ capability: String, _ payload: String) -> String {
        guard let tray else { return "{\"error\":\"undeclared\"}" }
        guard let value = kwyckrParseJSONRequest(payload)?["value"] as? String else {
            return "{\"error\":\"unsupported\"}"
        }
        return change(tray, capability, value)
    }

    private static func change(_ tray: MacOsTray, _ capability: String, _ value: String) -> String {
        switch capability {
        case "tray.title": tray.setTitle(value)
        case "tray.tooltip": tray.setTooltip(value)
        case "tray.icon": return tray.setIcon(value) ? "{\"ok\":true}" : "{\"error\":\"icon\"}"
        default: return "{\"error\":\"unsupported\"}"
        }
        return "{\"ok\":true}"
    }
}
