import AppKit
import WebKit

@main
private struct TrayItemCheck {
    @MainActor
    static func main() {
        _ = NSApplication.shared
        expect(MacOsTrayCalls.answer("tray.title", "{\"value\":\"early\"}") == "{\"error\":\"undeclared\"}", "no tray")
        let tray = MacOsTray("Meters", "shared/tray.png", true, "Meters", [],
                             { (event: String) -> Bool in false }, { (id: String) -> Bool in false },
                             { (route: String?) -> Void in }, { () -> Bool in false })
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
        print("macos tray item passed")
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
