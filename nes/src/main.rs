use std::path::PathBuf;

fn main() {
    let _nes = nes_core::Nes::new(PathBuf::from("./assets/nestest.nes")).unwrap();
}
