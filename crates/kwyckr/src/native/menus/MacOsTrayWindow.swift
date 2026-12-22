@MainActor
final class MacOsTrayWindow: NSViewController, NSPopoverDelegate {
    private static let reopenDelay: TimeInterval = 0.25
    private static let escapeKey: UInt16 = 53
    private static let screenMargin: CGFloat = 40
    private let label: String
    private let size: NSSize
    private let closeOnBlur: Bool
    private let popoverMaterial: Bool
    private let createPage: () -> WKWebView
    private let record: (String) -> Void
    private let popover = NSPopover()
    private var closedAt: TimeInterval = -MacOsTrayWindow.reopenDelay
    private weak var anchor: NSView?
    private var page: WKWebView?

    init(_ label: String, _ size: NSSize, _ closeOnBlur: Bool, _ popoverMaterial: Bool,
         _ createPage: @escaping () -> WKWebView, _ record: @escaping (String) -> Void) {
        self.label = label
        self.size = size
        self.closeOnBlur = closeOnBlur
        self.popoverMaterial = popoverMaterial
        self.createPage = createPage
        self.record = record
        super.init(nibName: nil, bundle: nil)
        popover.behavior = .applicationDefined
        popover.contentViewController = self
        popover.delegate = self
    }

    required init?(coder: NSCoder) {
        nil
    }

    override func loadView() {
        let created = createPage()
        page = created
        record("tray.page.created")
        view = popoverMaterial ? MacOsTrayWindow.behind(created) : created
    }

    func toggle(_ button: NSView, _ item: String) {
        let sameItem = anchor === button
        if popover.isShown {
            popover.close()
            if !sameItem { open(button, item) }
        } else if !sameItem || ProcessInfo.processInfo.systemUptime - closedAt >= Self.reopenDelay {
            open(button, item)
        }
    }

    func close() {
        if popover.isShown { popover.close() }
    }

    override func keyDown(with event: NSEvent) {
        guard event.keyCode == Self.escapeKey else {
            super.keyDown(with: event)
            return
        }
        popover.close()
    }

    override func cancelOperation(_ sender: Any?) {
        popover.close()
    }

    func popoverDidClose(_ notification: Notification) {
        closedAt = ProcessInfo.processInfo.systemUptime
        NotificationCenter.default.removeObserver(self, name: NSWindow.didResignKeyNotification, object: nil)
        tell("background")
        record("tray.window.closed")
    }

    @objc private func blurred(_ notification: Notification) {
        if closeOnBlur { popover.close() }
    }

    private func open(_ button: NSView, _ item: String) {
        anchor = button
        popover.contentSize = fitted(button.window?.screen)
        NSApplication.shared.activate(ignoringOtherApps: true)
        popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
        guard let window = view.window else { return }
        window.title = label
        window.setAccessibilityLabel(label)
        window.makeKey()
        window.makeFirstResponder(page ?? view)
        NotificationCenter.default.addObserver(
            self, selector: #selector(blurred(_:)), name: NSWindow.didResignKeyNotification, object: window)
        tell("foreground")
        announce(item)
        record("tray.window.opened")
        record("tray.window.item." + item)
    }

    private func fitted(_ screen: NSScreen?) -> NSSize {
        guard let visible = screen?.visibleFrame.size else { return size }
        return NSSize(width: min(size.width, visible.width - Self.screenMargin),
                      height: min(size.height, visible.height - Self.screenMargin))
    }

    private func announce(_ item: String) {
        page?.evaluateJavaScript("globalThis.__kwyckrTrayItem='" + item
            + "';globalThis.dispatchEvent(new CustomEvent('trayopen',{detail:{item:'" + item + "'}}))")
    }

    private static func behind(_ page: WKWebView) -> NSView {
        let effect = NSVisualEffectView()
        effect.material = .popover
        effect.blendingMode = .behindWindow
        effect.state = .followsWindowActiveState
        page.underPageBackgroundColor = .clear
        page.autoresizingMask = [.width, .height]
        effect.addSubview(page)
        return effect
    }

    private func tell(_ state: String) {
        page?.evaluateJavaScript("globalThis.__tachyonApplicationState?.('" + state + "')")
    }
}
