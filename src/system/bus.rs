use crate::system::cartridge::Cartridge;
use crate::system::ppu::Ppu;
use anyhow::Result;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

pub struct Bus {
    cartridge: Rc<RefCell<Cartridge>>,
    ppu: Ppu,

    cpu_ram: [u8; 0x800],
}

impl Bus {
    pub fn new(path: &Path) -> Result<Self> {
        let cartridge = Rc::new(RefCell::new(Cartridge::from_filepath(&path)?));
        let ppu = Ppu::new(cartridge.clone());

        Ok(Self {
            cartridge,
            ppu,
            cpu_ram: [0; 0x800],
        })
    }

    pub fn cpu_read(&self, addr: u16) -> u8 {
        if addr <= 0x1FFF {
            return self.cpu_ram[(addr & 0x7FF) as usize];
        } else if addr <= 0x3FFF {
            //return self.ppu.cpu_read(addr & 0x0007, data)
        } else if addr >= 0x4020 {
            return self.cartridge.borrow().cpu_read(addr)
        }

        0
    }

    pub fn cpu_write(&mut self, addr: u16, data: u8) {
        if addr <= 0x1FFF {
            self.cpu_ram[(addr & 0x7FF) as usize] = data;
        } else if addr <= 0x3FFF {
            //self.ppu.cpu_write(addr & 0x0007, data)
        } else if addr >= 0x4020 {
            self.cartridge.borrow_mut().cpu_write(addr, data);
        }
    }

    pub fn ppu_read(&self, addr: u16) -> u8 {
        todo!()
    }

    pub fn ppu_write(&mut self, addr: u16, data: u8) {
        todo!()
    }
}
