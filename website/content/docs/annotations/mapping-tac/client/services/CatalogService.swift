@Service
final class CatalogService {
    var title: String = "Not mapped."

    func load() {
        title = "This service does not map yet."
    }
}
