pub struct RustHostProviders;

impl RustHostProviders {
    const NAMES: [&'static str; 2] = ["TrayItem", "LoginItem"];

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
