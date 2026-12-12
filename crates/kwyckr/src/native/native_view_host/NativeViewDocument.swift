struct NativeViewDocument: Decodable {
    static let supportedVersion = 1
    let version: Int
    let root: NativeViewNode

    var supported: Bool {
        version == NativeViewDocument.supportedVersion
    }
}
