enum LoginItemStatus: String, Codable {
    case enabled, disabled, requiresApproval, denied, unsupported, unavailable, disposed
}
