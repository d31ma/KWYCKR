import AppKit
import WebKit

@main
private struct TrayItemCheck {
    @MainActor
    static func main() {
        _ = NSApplication.shared
        expect(MacOsTrayCalls.answer("tray.title", "{\"value\":\"early\"}") == "{\"error\":\"undeclared\"}", "no tray")
        let tray = item("")
        MacOsTrayCalls.trays = [tray]
        guard let button = tray.button else { return expect(false, "no status button") }
        let first = button.image
        change("title", "42%")
        expect(button.title == "42%", "title")
        expect(button.imagePosition == .imageLeading, "the title is beside the icon")
        expect(button.accessibilityValue() as? String == "42%", "a screen reader hears the title")
        change("title", "")
        expect(button.title.isEmpty && button.imagePosition == .imageOnly, "an empty title leaves the icon")
        change("tooltip", "Processor 42%")
        expect(button.toolTip == "Processor 42%", "tooltip")
        expect(button.accessibilityLabel() == "Processor 42%", "accessibility label")
        change("icon", "shared/hot.png")
        expect(button.image != nil && button.image !== first, "icon")
        expect(button.image?.isTemplate == true, "the new icon keeps the template setting")
        let second = button.image
        for icon in ["shared/none.png", "shared/text.png", "../../MacOS/TrayCheck"] {
            let answer = MacOsTrayCalls.answer("tray.icon", "{\"value\":\"" + icon + "\"}")
            expect(answer == "{\"error\":\"icon\"}", icon)
        }
        expect(button.image === second, "a wrong icon changes nothing")
        expect(MacOsTrayCalls.answer("tray.flash", "{\"value\":\"x\"}") == "{\"error\":\"unsupported\"}", "unknown call")
        expect(MacOsTrayCalls.answer("tray.title", "{}") == "{\"error\":\"unsupported\"}", "no value")
        expect(MacOsTrayCalls.showsItem, "an item shows at the start")
        change("visible", "false")
        expect(!tray.isVisible && !MacOsTrayCalls.showsItem, "the item is hidden")
        change("visible", "true")
        expect(tray.isVisible && MacOsTrayCalls.showsItem, "the item shows again")
        checkRuns(tray)
        checkSeveral(tray)
        print("macos tray item passed")
    }

    @MainActor
    private static func checkRuns(_ tray: MacOsTray) {
        guard let button = tray.button else { return expect(false, "no status button") }
        let request = "{\"value\":\"88% R:1\",\"runs\":\"yellow:3,blue:3,default:1\"}"
        expect(MacOsTrayCalls.answer("tray.runs", request) == "{\"ok\":true}", "runs")
        let text = button.attributedTitle
        expect(text.string == "88% R:1", "the runs make the title")
        expect(button.accessibilityValue() as? String == "88% R:1", "a screen reader hears the runs as text")
        expect(colour(text, 0) == NSColor.systemYellow, "the first run is yellow")
        expect(colour(text, 4) == NSColor.systemBlue, "the second run is blue")
        expect(colour(text, 6) == nil, "a default run keeps the menu bar colour")
        let font = text.attribute(.font, at: 0, effectiveRange: nil) as? NSFont
        expect(font == button.font, "the runs keep the monospaced digit font")
        for wrong in ["pink:1", "red:9", "red:x", "", "red:3,blue"] {
            let bad = "{\"value\":\"88% R:1\",\"runs\":\"" + wrong + "\"}"
            expect(MacOsTrayCalls.answer("tray.runs", bad) == "{\"error\":\"unsupported\"}", "bad runs " + wrong)
        }
        change("title", "1%")
        expect(colour(button.attributedTitle, 0) != NSColor.systemYellow, "a plain title drops the colours")
        let free = tray.length
        change("width", "100% 12.0 cores")
        let fixed = tray.length
        expect(fixed > free, "the sample is wider than the title")
        change("title", "100%")
        expect(tray.length == fixed, "a longer title keeps the fixed width")
        change("title", "1%")
        expect(tray.length == fixed && button.title == "1%", "a shorter title keeps the fixed width")
        change("width", "")
        expect(tray.length == NSStatusItem.variableLength, "an empty sample lets the width follow the title")
        change("title", "")
    }

    private static func colour(_ text: NSAttributedString, _ index: Int) -> NSColor? {
        text.attribute(.foregroundColor, at: index, effectiveRange: nil) as? NSColor
    }

    @MainActor
    private static func checkSeveral(_ first: MacOsTray) {
        let memory = item("memory")
        let disk = item("disk")
        MacOsTrayCalls.trays = [memory, disk]
        expect(MacOsTrayCalls.answer("tray.title", "{\"value\":\"8 GB\",\"id\":\"memory\"}") == "{\"ok\":true}", "named item")
        expect(memory.button?.title == "8 GB", "the named item changes")
        expect(disk.button?.title == "" && first.button?.title == "", "the other items do not change")
        expect(MacOsTrayCalls.answer("tray.title", "{\"value\":\"x\"}") == "{\"error\":\"unnamed\"}", "no id")
        expect(MacOsTrayCalls.answer("tray.title", "{\"value\":\"x\",\"id\":\"fan\"}") == "{\"error\":\"unknown\"}", "unknown id")
        expect(MacOsTrayCalls.answer("tray.visible", "{\"value\":\"false\",\"id\":\"disk\"}") == "{\"ok\":true}", "hide one")
        expect(!disk.isVisible && memory.isVisible && MacOsTrayCalls.showsItem, "only the named item is hidden")
        expect(item("disk").isVisible, "an item that was hidden shows at the next start")
    }

    @MainActor
    private static func item(_ id: String) -> MacOsTray {
        MacOsTray(id, "Meters", "shared/tray.png", true, "Meters", [],
                  { (event: String) -> Bool in false }, { (id: String) -> Bool in false },
                  { (route: String?) -> Void in }, { () -> Bool in false })
    }

    @MainActor
    private static func change(_ part: String, _ text: String) {
        expect(MacOsTrayCalls.answer("tray." + part, "{\"value\":\"" + text + "\"}") == "{\"ok\":true}", part)
    }

    private static func expect(_ valid: Bool, _ message: String) {
        guard !valid else { return }
        print("tray item check failed: " + message)
        exit(1)
    }
}
