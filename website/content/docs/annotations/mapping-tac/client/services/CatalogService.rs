#[Service]
struct CatalogService { title: String }
impl CatalogService {
    fn new() -> Self { Self { title: String::from("Not mapped.") } }

    pub fn load(&mut self) {
        self.title = String::from("This service does not map yet.");
    }
}
