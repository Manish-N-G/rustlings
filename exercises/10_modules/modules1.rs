// TODO: Fix the compiler error about calling a private function.
mod sausage_factory {
    // Don't let anybody outside of this module see this!
    fn get_secret_recipe() -> String {
        String::from("Ginger")
    }

    pub fn make_sausage() {
        get_secret_recipe();
        println!("sausage!");
    }
}

fn main() {
    // I dont need to call super here as main function is in the same level as the mod
    // And since they are in the same level and in the same file, it can be accessed.
    // However, the functions inside have to be made pub to be able to access them.
    // Everything is private in Rust by default.
    sausage_factory::make_sausage();
}
