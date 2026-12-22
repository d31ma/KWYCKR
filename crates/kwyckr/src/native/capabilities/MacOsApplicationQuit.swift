@MainActor
final class MacOsApplicationQuit {
    static let shared = MacOsApplicationQuit()
    static let prefix = "application."
    static let capability = "application.quit"
    var granted: Bool = false

    func call() -> String {
        guard granted else { return "{\"error\":\"denied\"}" }
        DispatchQueue.main.async { NSApplication.shared.terminate(nil) }
        return "{\"ok\":true}"
    }
}
