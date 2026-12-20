enum LoginItemStatus: String, Codable {
    case enabled, disabled, requiresApproval, denied, unsupported, unavailable, disposed

    static func read(_ answer: String) -> LoginItemStatus {
        guard let values = try? JSONDecoder().decode([String: String].self, from: Data(answer.utf8)),
              let status = values["status"] else { return .unsupported }
        return LoginItemStatus(rawValue: status) ?? .unavailable
    }
}
