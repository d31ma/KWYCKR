@MainActor
final class MacOsTray: NSObject, NSMenuDelegate {
    private let statusItem: NSStatusItem
    private let name: String
    private let template: Bool
    private var title = ""
    private let items: [MacOsTrayItem]
    private let ready: (String) -> Bool
    private let perform: (String) -> Bool
    private let show: (String?) -> Void
    private let pageShown: () -> Bool
    private var declared: [NSMenuItem] = []
    private var window: MacOsTrayWindow?
    private var choices: NSMenu?
    let id: String
    let iconEvent: String
    var isVisible: Bool { statusItem.isVisible }
    var length: CGFloat { statusItem.length }
    var button: NSStatusBarButton? { statusItem.button }

    init(_ id: String, _ name: String, _ icon: String, _ template: Bool, _ tooltip: String, _ items: [MacOsTrayItem],
         _ ready: @escaping (String) -> Bool, _ perform: @escaping (String) -> Bool,
         _ show: @escaping (String?) -> Void, _ pageShown: @escaping () -> Bool) {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if !id.isEmpty { statusItem.autosaveName = "tray." + id }
        self.id = id
        self.name = name
        self.template = template
        self.items = items
        self.ready = ready
        self.perform = perform
        self.show = show
        self.pageShown = pageShown
        let image = MacOsTray.image(icon, template)
        iconEvent = image == nil ? "tray.icon.missing" : "tray.icon.loaded"
        super.init()
        button?.font = .monospacedDigitSystemFont(ofSize: NSFont.menuBarFont(ofSize: 0).pointSize, weight: .regular)
        button?.image = image
        setTooltip(tooltip)
        setTitle("")
        statusItem.menu = menu(name)
        statusItem.isVisible = true
    }

    func setTitle(_ title: String) {
        self.title = title
        button?.setAccessibilityValue(title)
        guard button?.image != nil else {
            button?.title = title.isEmpty ? name : title
            return
        }
        button?.title = title
        button?.imagePosition = title.isEmpty ? .imageOnly : .imageLeading
    }

    func setRuns(_ text: String, _ layout: String) -> Bool {
        guard let coloured = MacOsTrayRuns.text(text, layout, button?.font) else { return false }
        setTitle(text)
        button?.attributedTitle = coloured
        return true
    }

    func setWidth(_ sample: String) {
        guard let button = button, !sample.isEmpty else {
            statusItem.length = NSStatusItem.variableLength
            return
        }
        let shown = title
        let coloured = button.attributedTitle
        setTitle(sample)
        let width = ceil(button.fittingSize.width)
        setTitle(shown)
        button.attributedTitle = coloured
        statusItem.length = width
    }

    func setTooltip(_ tooltip: String) {
        button?.toolTip = tooltip
        button?.setAccessibilityLabel(tooltip)
    }

    func setIcon(_ icon: String) -> Bool {
        guard let image = MacOsTray.image(icon, template) else { return false }
        button?.image = image
        setTitle(title)
        return true
    }

    func setVisible(_ visible: Bool) {
        if !visible { window?.close() }
        statusItem.isVisible = visible
    }

    func attach(_ window: MacOsTrayWindow) {
        guard let button = statusItem.button else { return }
        self.window = window
        choices = statusItem.menu
        statusItem.menu = nil
        button.target = self
        button.action = #selector(clicked(_:))
        button.sendAction(on: [.leftMouseDown, .rightMouseDown])
        button.setAccessibilityCustomActions([
            NSAccessibilityCustomAction(name: "Show menu", target: self, selector: #selector(showChoices)),
        ])
    }

    @objc private func clicked(_ button: NSStatusBarButton) {
        let event = NSApplication.shared.currentEvent
        if event?.type == .rightMouseDown || event?.modifierFlags.contains(.control) == true {
            _ = showChoices()
        } else {
            window?.toggle(button, id)
        }
    }

    func removeMenu() {
        choices = nil
        statusItem.menu = nil
        button?.setAccessibilityCustomActions([])
    }

    @objc private func showChoices() -> Bool {
        guard let choices else { return false }
        statusItem.menu = choices
        statusItem.button?.performClick(nil)
        statusItem.menu = nil
        return true
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        declared.forEach { (item: NSMenuItem) -> Void in item.isEnabled = enabled(item) != nil }
    }

    @objc private func openWindow(_ item: NSMenuItem) {
        show(nil)
    }

    @objc private func run(_ item: NSMenuItem) {
        guard let entry = enabled(item) else {
            NSSound.beep()
            return
        }
        if !entry.route.isEmpty {
            show(entry.route)
        } else if !perform(entry.id) {
            NSSound.beep()
        }
    }

    private func enabled(_ item: NSMenuItem) -> MacOsTrayItem? {
        guard items.count <= 32, let entry = item.representedObject as? MacOsTrayItem,
              let known = items.first(where: { (declared: MacOsTrayItem) -> Bool in declared.id == entry.id }) else { return nil }
        guard known.route.isEmpty, !known.event.isEmpty else { return known }
        return pageShown() && ready(known.event) ? known : nil
    }

    private func menu(_ name: String) -> NSMenu {
        let menu = NSMenu(title: name)
        menu.autoenablesItems = false
        menu.delegate = self
        let opener = NSMenuItem(title: "Open " + name, action: #selector(openWindow(_:)), keyEquivalent: "")
        opener.target = self
        menu.addItem(opener)
        if !items.isEmpty { menu.addItem(.separator()) }
        declared = items.map { (entry: MacOsTrayItem) -> NSMenuItem in
            let item = NSMenuItem(title: entry.label, action: #selector(run(_:)), keyEquivalent: "")
            item.identifier = NSUserInterfaceItemIdentifier(entry.id)
            item.target = self
            item.representedObject = entry
            return item
        }
        declared.forEach { (item: NSMenuItem) -> Void in menu.addItem(item) }
        menu.addItem(.separator())
        let quit = NSMenuItem(title: "Quit " + name, action: #selector(NSApplication.terminate(_:)), keyEquivalent: "")
        quit.target = NSApplication.shared
        menu.addItem(quit)
        return menu
    }

    private static func image(_ icon: String, _ template: Bool) -> NSImage? {
        guard let resources = Bundle.main.resourceURL else { return nil }
        let root = resources.appendingPathComponent("WebBundle").standardizedFileURL
        let file = root.appendingPathComponent(icon).standardizedFileURL
        guard file.path.hasPrefix(root.path + "/"), let image = NSImage(contentsOf: file) else { return nil }
        let height: CGFloat = 18
        let width = image.size.height > 0 ? image.size.width * height / image.size.height : height
        image.size = NSSize(width: width, height: height)
        image.isTemplate = template
        return image
    }
}
