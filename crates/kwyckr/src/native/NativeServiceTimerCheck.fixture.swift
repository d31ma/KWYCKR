import Foundation

@_silgen_name("tac_native_application_start")
private func applicationStart() -> Bool

@_silgen_name("tac_native_application_shutdown")
private func applicationShutdown()

@MainActor
private final class Telemetry {
    static let shared = Telemetry()

    func record(_ event: String) { print("recorded " + event) }
}

@main
private struct ServiceTimerCheck {
    @MainActor
    static func main() {
        setvbuf(stdout, nil, _IONBF, 0)
        guard applicationStart() else { exit(1) }
        MacOsServiceTimers.shared.start()
        MacOsServiceTimers.shared.start()
        RunLoop.main.run(until: Date().addingTimeInterval(5.5))
        MacOsServiceTimers.shared.stop()
        applicationShutdown()
        print("stopped")
        RunLoop.main.run(until: Date().addingTimeInterval(2))
        print("no run after stop")
    }
}
