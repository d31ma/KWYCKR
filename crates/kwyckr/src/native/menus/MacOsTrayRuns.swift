import AppKit

enum MacOsTrayRuns {
    static let colours: [String: NSColor?] = [
        "default": nil,
        "yellow": NSColor.systemYellow,
        "red": NSColor.systemRed,
        "blue": NSColor.systemBlue,
        "purple": NSColor.systemPurple,
        "orange": NSColor.systemOrange,
        "green": NSColor.systemGreen,
        "secondary": NSColor.secondaryLabelColor,
    ]

    static func text(_ text: String, _ layout: String, _ font: NSFont?) -> NSAttributedString? {
        let scalars = Array(text.unicodeScalars)
        let runs = layout.split(separator: ",", omittingEmptySubsequences: false).map(run)
        guard !runs.isEmpty, runs.allSatisfy({ (run: (NSColor?, Int)?) -> Bool in run != nil }) else { return nil }
        guard runs.reduce(0, { (total: Int, run: (NSColor?, Int)?) -> Int in total + (run?.1 ?? 0) }) == scalars.count else { return nil }
        let result = NSMutableAttributedString()
        var start = 0
        for case let (colour, count)? in runs {
            let part = String(String.UnicodeScalarView(scalars[start..<(start + count)]))
            result.append(NSAttributedString(string: part, attributes: attributes(colour, font)))
            start += count
        }
        return result
    }

    private static func run(_ entry: Substring) -> (NSColor?, Int)? {
        let parts = entry.split(separator: ":", omittingEmptySubsequences: false)
        guard parts.count == 2, let colour = colours[String(parts[0])], let count = Int(parts[1]), count > 0 else { return nil }
        return (colour, count)
    }

    private static func attributes(_ colour: NSColor?, _ font: NSFont?) -> [NSAttributedString.Key: Any] {
        var attributes: [NSAttributedString.Key: Any] = [:]
        if let font = font { attributes[.font] = font }
        if let colour = colour { attributes[.foregroundColor] = colour }
        return attributes
    }
}
