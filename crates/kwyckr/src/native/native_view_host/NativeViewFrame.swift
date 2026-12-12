struct NativeViewFrame: Decodable {
    static let largestPosition = 16384.0
    let x: Double
    let y: Double
    let width: Double
    let height: Double

    var valid: Bool {
        [x, y, width, height].allSatisfy(NativeViewFrame.inRange)
    }

    private static func inRange(_ value: Double) -> Bool {
        value.isFinite && abs(value) <= largestPosition
    }
}
