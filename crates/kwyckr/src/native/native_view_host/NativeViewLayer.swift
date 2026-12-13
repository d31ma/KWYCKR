import AppKit
import SwiftUI
import WebKit

@MainActor
final class NativeViewLayer {
    static let shared = NativeViewLayer()
    static let mostViews = 64
    static let smallestZoom: CGFloat = 0.1
    static let showOperation = "view.show"
    static let patchOperation = "view.patch"
    static let frameOperation = "view.frame"
    static let removeOperation = "view.remove"
    static let unknownOperation = "unknown native view operation"
    static let invalidPayload = "native view payload is not valid"
    static let refusedKey = "native view key is not allowed"
    static let invalidPlaceholder = "native view placeholder is not valid"
    static let unsupportedDocument = "native view document is not supported"
    static let invalidFrame = "native view frame is not valid"
    static let missingView = "native view is not shown"
    static let missingWebView = "native view has no web view"
    static let tooManyViews = "too many native views"

    private weak var webView: WKWebView?
    private var views: [String: NSHostingView<NativeViewRenderer>] = [:]

    func call(_ capability: String, _ payload: String, _ webView: WKWebView?) -> String {
        self.webView = webView
        return route(capability, payload)
    }

    func removeAll() {
        views.values.forEach { $0.removeFromSuperview() }
        views.removeAll()
    }

    private func route(_ capability: String, _ payload: String) -> String {
        switch capability {
        case NativeViewLayer.showOperation:
            return perform(NativeViewShowRequest.self, payload, showProblem, place)
        case NativeViewLayer.patchOperation:
            return perform(NativeViewPatchRequest.self, payload, patchProblem, replace)
        case NativeViewLayer.frameOperation:
            return perform(NativeViewFrameRequest.self, payload, frameProblem, move)
        case NativeViewLayer.removeOperation:
            return perform(NativeViewRemoveRequest.self, payload, removeProblem, remove)
        default:
            return NativeViewMessages.refused(NativeViewLayer.unknownOperation)
        }
    }

    private func perform<Request: Decodable>(
        _ type: Request.Type,
        _ payload: String,
        _ problem: @MainActor (Request) -> String?,
        _ apply: @MainActor (Request) -> Void
    ) -> String {
        guard let request = NativeViewMessages.decode(type, payload) else {
            return NativeViewMessages.refused(NativeViewLayer.invalidPayload)
        }
        guard let reason = problem(request) else {
            apply(request)
            return NativeViewMessages.accepted()
        }
        return NativeViewMessages.refused(reason)
    }

    private func showProblem(_ request: NativeViewShowRequest) -> String? {
        NativeViewCheck.firstFailure([
            NativeViewCheck(
                passed: NativeViewMessages.validIdentifier(request.placeholderId),
                reason: NativeViewLayer.invalidPlaceholder),
            NativeViewCheck(passed: NativeViewMessages.allowed(request.key), reason: NativeViewLayer.refusedKey),
            NativeViewCheck(passed: request.document.supported, reason: NativeViewLayer.unsupportedDocument),
            NativeViewCheck(passed: request.frame.valid, reason: NativeViewLayer.invalidFrame),
            NativeViewCheck(
                passed: NativeViewContainer.containerOf(webView) != nil,
                reason: NativeViewLayer.missingWebView),
            NativeViewCheck(passed: hasRoom(request.placeholderId), reason: NativeViewLayer.tooManyViews),
        ])
    }

    private func patchProblem(_ request: NativeViewPatchRequest) -> String? {
        NativeViewCheck.firstFailure([
            NativeViewCheck(passed: shown(request.placeholderId), reason: NativeViewLayer.missingView),
            NativeViewCheck(passed: request.document.supported, reason: NativeViewLayer.unsupportedDocument),
        ])
    }

    private func frameProblem(_ request: NativeViewFrameRequest) -> String? {
        NativeViewCheck.firstFailure([
            NativeViewCheck(passed: shown(request.placeholderId), reason: NativeViewLayer.missingView),
            NativeViewCheck(passed: request.frame.valid, reason: NativeViewLayer.invalidFrame),
        ])
    }

    private func removeProblem(_ request: NativeViewRemoveRequest) -> String? {
        NativeViewCheck.firstFailure([
            NativeViewCheck(passed: shown(request.placeholderId), reason: NativeViewLayer.missingView),
        ])
    }

    private func shown(_ placeholderId: String) -> Bool {
        views[placeholderId] != nil
    }

    private func hasRoom(_ placeholderId: String) -> Bool {
        shown(placeholderId) || views.count < NativeViewLayer.mostViews
    }

    private func place(_ request: NativeViewShowRequest) {
        views[request.placeholderId]?.removeFromSuperview()
        let view = NSHostingView(rootView: renderer(request.placeholderId, request.document.root))
        view.frame = rectangle(request.frame)
        NativeViewContainer.containerOf(webView)?.addSubview(view, positioned: .above, relativeTo: webView)
        views[request.placeholderId] = view
    }

    private func replace(_ request: NativeViewPatchRequest) {
        views[request.placeholderId]?.rootView = renderer(request.placeholderId, request.document.root)
    }

    private func move(_ request: NativeViewFrameRequest) {
        let view = views[request.placeholderId]
        view?.frame = rectangle(request.frame)
        view?.isHidden = !request.visible
    }

    private func remove(_ request: NativeViewRemoveRequest) {
        views.removeValue(forKey: request.placeholderId)?.removeFromSuperview()
    }

    private func renderer(_ placeholderId: String, _ root: NativeViewNode) -> NativeViewRenderer {
        NativeViewRenderer(node: root) { [weak self] nodeId in
            self?.send(NativeViewEvent(placeholderId: placeholderId, nodeId: nodeId, event: NativeViewEvent.tap))
        }
    }

    private func send(_ event: NativeViewEvent) {
        guard let script = event.script() else { return }
        webView?.evaluateJavaScript(script)
    }

    private func rectangle(_ frame: NativeViewFrame) -> NSRect {
        let zoom = max(webView?.pageZoom ?? 1, NativeViewLayer.smallestZoom)
        let width = CGFloat(max(frame.width, 0)) * zoom
        let height = CGFloat(max(frame.height, 0)) * zoom
        let top = pageTop(CGFloat(frame.y) * zoom, height)
        return outside(NSRect(x: CGFloat(frame.x) * zoom, y: top, width: width, height: height))
    }

    private func outside(_ rectangle: NSRect) -> NSRect {
        guard let webView, let container = NativeViewContainer.containerOf(webView) else { return rectangle }
        return webView.convert(rectangle, to: container)
    }

    private func pageTop(_ top: CGFloat, _ height: CGFloat) -> CGFloat {
        guard let webView, !webView.isFlipped else { return top }
        return webView.bounds.height - top - height
    }
}
