@_silgen_name("native_service_timer_milliseconds")
private func nativeServiceTimerMilliseconds(_ index: UInt32) -> UInt64

@_silgen_name("native_service_timer_name")
private func nativeServiceTimerName(_ index: UInt32) -> UnsafePointer<CChar>?

@_silgen_name("native_service_timer_run")
private func nativeServiceTimerRun(_ index: UInt32) -> Int32

@MainActor
private final class MacOsServiceTimers {
    static let shared = MacOsServiceTimers()
    private static let mostTimers: UInt32 = 1024
    private static let millisecondsPerSecond: Double = 1000
    private static let toleranceShare: Double = 0.1
    private static let ran: Int32 = 0
    private static let failed: Int32 = 2
    private var timers: [Timer] = []
    private var failing: Set<UInt32> = []
    private var activity: NSObjectProtocol?

    func start() {
        guard timers.isEmpty else { return }
        timers = (0..<Self.mostTimers)
            .prefix { (index: UInt32) -> Bool in nativeServiceTimerMilliseconds(index) > 0 }
            .map { (index: UInt32) -> Timer in timer(index) }
        guard !timers.isEmpty else { return }
        activity = ProcessInfo.processInfo.beginActivity(
            options: .userInitiatedAllowingIdleSystemSleep, reason: "An application service runs on a timer")
    }

    func stop() {
        timers.forEach { (timer: Timer) -> Void in timer.invalidate() }
        timers = []
        activity.map { (held: NSObjectProtocol) -> Void in ProcessInfo.processInfo.endActivity(held) }
        activity = nil
    }

    private func timer(_ index: UInt32) -> Timer {
        let seconds = Double(nativeServiceTimerMilliseconds(index)) / Self.millisecondsPerSecond
        let timer = Timer(timeInterval: seconds, repeats: true) { (_: Timer) -> Void in
            MainActor.assumeIsolated { MacOsServiceTimers.shared.run(index) }
        }
        timer.tolerance = seconds * Self.toleranceShare
        RunLoop.main.add(timer, forMode: .common)
        return timer
    }

    private func run(_ index: UInt32) {
        let answer = nativeServiceTimerRun(index)
        if answer == Self.ran { failing.remove(index) }
        if answer == Self.failed { report(index) }
    }

    private func report(_ index: UInt32) {
        guard failing.insert(index).inserted, let name = nativeServiceTimerName(index) else { return }
        Telemetry.shared.record("timer.failed " + String(cString: name))
    }
}
