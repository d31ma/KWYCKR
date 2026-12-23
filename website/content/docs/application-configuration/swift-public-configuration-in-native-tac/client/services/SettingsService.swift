@Service
final class SettingsService {
    var title: String = "Products"
    var pageSize: Int = 20

    init() {
        (title, pageSize) = Self.settingsOrFallback()
    }

    private static func settingsOrFallback() -> (String, Int) {
        do {
            return try readSettings()
        } catch {
            return ("Configuration unavailable", 20)
        }
    }

    private static func readSettings() throws -> (String, Int) {
        let published = try BehaviorJSON.parse(
            "{\"tac\":{\"catalog\":{\"title\":\"Products\",\"page\":{\"size\":20}}}}")
        let settings = try Behaviors.properties(CatalogSettings.self, published)
        let values = try Behaviors.values(PublicValues.self, published)
        return (try values.get("title").text, try settings.get("pageSize").integer)
    }
}
