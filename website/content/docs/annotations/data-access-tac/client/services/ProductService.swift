@Service
final class ProductService {
    var summary: String = "Not loaded."

    func load() {
        summary = "This service does not read the store yet."
    }
}
