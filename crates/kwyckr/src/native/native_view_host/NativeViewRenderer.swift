import SwiftUI

@MainActor
struct NativeViewRenderer: View {
    let node: NativeViewNode
    let send: @MainActor (String) -> Void

    var body: some View {
        switch node.kind {
        case .verticalStack:
            stack
        case .text:
            text
        case .button:
            button
        }
    }

    private var stack: some View {
        VStack {
            ForEach(node.childNodes) { child in
                NativeViewRenderer(node: child, send: send)
            }
        }
    }

    private var text: some View {
        Text(node.text)
            .accessibilityLabel(Text(node.text))
            .accessibilityIdentifier(node.id)
    }

    private var button: some View {
        Button(node.label) {
            tap()
        }
        .accessibilityIdentifier(node.id)
    }

    private func tap() {
        guard node.tapMethod != nil else { return }
        send(node.id)
    }
}
