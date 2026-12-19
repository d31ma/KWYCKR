@Service
class CatalogService {
    var title: String = "Not mapped."

    fun load() {
        title = "This service does not map yet."
    }
}
