@MainActor
protocol MacOsLoginService {
    func status() -> LoginItemStatus
    func register()
    func unregister()
}
