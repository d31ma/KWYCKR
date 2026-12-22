pub struct RustHostProviders;

impl RustHostProviders {
    const NAMES: [&'static str; 3] = ["TrayItem", "LoginItem", "Application"];

    pub fn declared(source: &str) -> String {
        let own = crate::rust_graph::RustGraph::type_names(source);
        let missing = Self::NAMES
            .iter()
            .filter(|name| !own.contains(**name))
            .flat_map(|name| ["\n#[derive(Default)]\nstruct ", name, " {}\n"])
            .collect::<String>();
        format!("{source}{missing}")
    }
}
