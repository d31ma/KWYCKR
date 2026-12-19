[Service]
public class ProductService {
    public string summary = "Not loaded.";

    public void load() {
        summary = "This service does not read the store yet.";
    }
}
