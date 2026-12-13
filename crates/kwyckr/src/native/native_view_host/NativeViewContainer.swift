import AppKit
import WebKit

@MainActor
final class NativeViewContainer: NSView {
    static func content(_ webView: WKWebView) -> NSView {
        guard !NativeViewMessages.allowedKeys.isEmpty else { return webView }
        return NativeViewContainer(webView)
    }

    static func holds(_ content: NSView?, _ webView: WKWebView) -> Bool {
        content === webView || containerOf(webView) === content
    }

    static func containerOf(_ webView: WKWebView?) -> NativeViewContainer? {
        webView?.superview as? NativeViewContainer
    }

    init(_ webView: WKWebView) {
        super.init(frame: webView.frame)
        webView.frame = bounds
        webView.autoresizingMask = [.width, .height]
        addSubview(webView)
    }

    required init?(coder: NSCoder) {
        nil
    }
}
