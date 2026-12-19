@Service
class ProductService {
    var summary: String = "Not loaded."

    fun load() {
        summary = "This service does not read the store yet."
    }
}
