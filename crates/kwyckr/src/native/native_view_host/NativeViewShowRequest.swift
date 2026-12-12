struct NativeViewShowRequest: Decodable {
    let placeholderId: String
    let key: String
    let document: NativeViewDocument
    let frame: NativeViewFrame
}
