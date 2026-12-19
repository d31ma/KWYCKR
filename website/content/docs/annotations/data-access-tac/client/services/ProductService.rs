#[Service]
struct ProductService { summary: String }
impl ProductService {
    fn new() -> Self { Self { summary: String::from("Not loaded.") } }

    pub fn load(&mut self) {
        self.summary = String::from("This service does not read the store yet.");
    }
}
