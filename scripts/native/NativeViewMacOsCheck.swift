import AppKit
import ApplicationServices
import Foundation

@main
@MainActor
private struct NativeViewMacOsCheck {
    private static let waitSeconds: TimeInterval = 60
    private static let pauseSeconds: TimeInterval = 0.2
    private static let deepestLevel = 128
    private static let usage = "Usage: NativeViewMacOsCheck <bundle id> wait <id> <text> | press <id> | dump"
    private static let dumpAction = "dump"

    static func main() throws {
        let arguments = Array(CommandLine.arguments.dropFirst())
        guard AXIsProcessTrusted() else { throw failure("This process has no macOS Accessibility permission") }
        guard arguments.count >= 2 else { throw failure(usage) }
        guard arguments[1] != dumpAction else { return dump(bundle: arguments[0]) }
        guard arguments.count >= 3 else { throw failure(usage) }
        let element = try waitFor(bundle: arguments[0], identifier: arguments[2], text: arguments.dropFirst(3).first)
        try act(arguments[1], on: element)
    }

    private static func dump(bundle: String) {
        let lines = windows(bundle: bundle).flatMap { collect($0, level: 0) }.map(describe)
        print(lines.joined(separator: "\n"))
    }

    private static func describe(_ element: AXUIElement) -> String {
        let names = [kAXRoleAttribute, kAXIdentifierAttribute, kAXTitleAttribute, kAXValueAttribute, kAXDescriptionAttribute]
        return names.map { "\($0)=\(attribute(element, $0) as? String ?? "")" }.joined(separator: " ")
    }

    private static func act(_ action: String, on element: AXUIElement) throws {
        guard action == "press" else { return }
        let result = AXUIElementPerformAction(element, kAXPressAction as CFString)
        guard result == .success else { throw failure("AXPress failed with \(result.rawValue)") }
    }

    private static func waitFor(bundle: String, identifier: String, text: String?) throws -> AXUIElement {
        let deadline = Date().addingTimeInterval(waitSeconds)
        while Date() < deadline {
            if let element = find(bundle: bundle, identifier: identifier, text: text) { return element }
            RunLoop.current.run(until: Date().addingTimeInterval(pauseSeconds))
        }
        throw failure("No element with the id '\(identifier)' and the text '\(text ?? "")' after \(Int(waitSeconds)) s")
    }

    private static func find(bundle: String, identifier: String, text: String?) -> AXUIElement? {
        windows(bundle: bundle).flatMap { collect($0, level: 0) }.first {
            matches($0, identifier: identifier, text: text)
        }
    }

    private static func windows(bundle: String) -> [AXUIElement] {
        guard let running = NSRunningApplication.runningApplications(withBundleIdentifier: bundle).first else { return [] }
        let application = AXUIElementCreateApplication(running.processIdentifier)
        return (attribute(application, kAXWindowsAttribute) as? [AXUIElement]) ?? []
    }

    private static func collect(_ element: AXUIElement, level: Int) -> [AXUIElement] {
        guard level <= deepestLevel else { return [] }
        let children = (attribute(element, kAXChildrenAttribute) as? [AXUIElement]) ?? []
        return [element] + children.flatMap { collect($0, level: level + 1) }
    }

    private static func matches(_ element: AXUIElement, identifier: String, text: String?) -> Bool {
        guard attribute(element, kAXIdentifierAttribute) as? String == identifier else { return false }
        return text.map { texts(of: element).contains($0) } ?? true
    }

    private static func texts(of element: AXUIElement) -> [String] {
        [kAXTitleAttribute, kAXValueAttribute, kAXDescriptionAttribute].compactMap {
            attribute(element, $0) as? String
        }
    }

    private static func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
        return value
    }

    private static func failure(_ message: String) -> NSError {
        NSError(domain: "NativeViewMacOsCheck", code: 1, userInfo: [NSLocalizedDescriptionKey: message])
    }
}
