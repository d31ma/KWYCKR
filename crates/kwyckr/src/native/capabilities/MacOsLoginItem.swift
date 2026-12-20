@MainActor
final class MacOsLoginItem {
    static let prefix = "loginItem."
    private let service: any MacOsLoginService
    var granted: Bool = false

    init(service: any MacOsLoginService) {
        self.service = service
    }

    func call(_ operation: String) -> String {
        guard granted else { return answer(.denied) }
        switch operation {
        case "status": return answer(service.status())
        case "register": return register()
        case "unregister": return unregister()
        default: return answer(.unavailable)
        }
    }

    private func register() -> String {
        service.register()
        return settled([.enabled, .requiresApproval])
    }

    private func unregister() -> String {
        service.unregister()
        return settled([.disabled])
    }

    private func settled(_ expected: [LoginItemStatus]) -> String {
        let status = service.status()
        return answer(expected.contains(status) ? status : .unavailable)
    }

    private func answer(_ status: LoginItemStatus) -> String {
        "{\"status\":\"" + status.rawValue + "\"}"
    }
}
