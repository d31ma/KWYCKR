struct NativeViewNode: Decodable, Identifiable {
    let id: String
    let kind: NativeViewKind
    let properties: NativeViewProperties?
    let events: NativeViewEvents?
    let children: [NativeViewNode]?

    var text: String {
        properties?.text ?? ""
    }

    var label: String {
        properties?.label ?? ""
    }

    var tapMethod: String? {
        events?.tap
    }

    var childNodes: [NativeViewNode] {
        children ?? []
    }
}
