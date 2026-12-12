struct NativeViewFrameRequest: Decodable {
    let placeholderId: String
    let x: Double
    let y: Double
    let width: Double
    let height: Double
    let visible: Bool

    var frame: NativeViewFrame {
        NativeViewFrame(x: x, y: y, width: width, height: height)
    }
}
