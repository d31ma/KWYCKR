pub struct TyHelp;

impl TyHelp {
    pub fn print(root: clap::Command, name: Option<&str>) {
        let mut root = root;
        Self::print_for(&mut root, name);
        println!();
    }

    fn print_for(root: &mut clap::Command, name: Option<&str>) {
        if let Some(subcommand) = name.and_then(|name| root.find_subcommand_mut(name)) {
            let _ = subcommand.print_long_help();
            return;
        }
        let _ = root.print_long_help();
    }
}
