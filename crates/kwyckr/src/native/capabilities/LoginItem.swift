final class LoginItem {
    private let scope: NativeCapabilityScope

    init(scope: NativeCapabilityScope) {
        self.scope = scope
    }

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
        guard scope.isActive else { return .disposed }
        return LoginItemStatus.read(scope.invoke("loginItem." + operation, "{\"owner\":\"" + scope.owner + "\"}"))
    }
}
