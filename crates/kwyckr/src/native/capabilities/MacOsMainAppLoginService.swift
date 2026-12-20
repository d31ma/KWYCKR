@MainActor
final class MacOsMainAppLoginService: MacOsLoginService {
    static let item = MacOsLoginItem(service: MacOsMainAppLoginService())
    private let service = SMAppService.mainApp

    func status() -> LoginItemStatus {
        switch service.status {
        case .enabled: return .enabled
        case .requiresApproval: return .requiresApproval
        case .notRegistered, .notFound: return .disabled
        @unknown default: return .unavailable
        }
    }

    func register() {
        do { try service.register() } catch { report("register", error) }
    }

    func unregister() {
        do { try service.unregister() } catch { report("unregister", error) }
    }

    private func report(_ operation: String, _ error: Error) {
        NSLog("The login item could not %@: %@", operation, error.localizedDescription)
    }
}
