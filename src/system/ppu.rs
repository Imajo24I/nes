use crate::system::cartridge::Cartridge;
use std::cell::RefCell;
use std::rc::Rc;

pub struct Ppu {
    cartridge: Rc<RefCell<Cartridge>>,

    name_table: [[u8; 1024]; 2],
    palette_table: [u8; 32],
}

impl Ppu {
    pub fn new(cartridge: Rc<RefCell<Cartridge>>) -> Self {
        Self {
            cartridge,
            name_table: [[0; 1024]; 2],
            palette_table: [0; 32],
        }
    }
}
