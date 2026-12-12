struct NativeViewCheck {
    let passed: Bool
    let reason: String

    static func firstFailure(_ checks: [NativeViewCheck]) -> String? {
        checks.first(where: NativeViewCheck.failed)?.reason
    }

    private static func failed(_ check: NativeViewCheck) -> Bool {
        !check.passed
    }
}
