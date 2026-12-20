final class LoginItem {
    private let owner = TacPageCapabilities.constructing

    func status() -> LoginItemStatus {
        answer("status")
    }

    func register() -> LoginItemStatus {
        answer("register")
    }

    func unregister() -> LoginItemStatus {
        answer("unregister")
    }

    private func answer(_ operation: String) -> LoginItemStatus {
        let text = TacPageCapabilities.answer(owner, "loginItem." + operation, [:])
        guard let values = tacParseJSON(text) as? [String: Any], let status = values["status"] as? String else { return .unsupported }
        return LoginItemStatus(rawValue: status) ?? .unavailable
    }
}
