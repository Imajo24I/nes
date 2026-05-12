pub trait Mapper {
    fn map_cpu_read(&self, addr: u16) -> usize;
    fn map_cpu_write(&self, addr: u16) -> usize;
    fn map_ppu_read(&self, addr: u16) -> usize;
    fn map_ppu_write(&self, addr: u16) -> usize;
}

pub struct NRom {
    prg_banks: u8,
    chr_banks: u8,
}

impl NRom {
    pub fn new(prg_banks: u8, chr_banks: u8) -> Self {
        Self { prg_banks, chr_banks }
    }
}

impl Mapper for NRom {
    fn map_cpu_read(&self, addr: u16) -> usize {
        if addr >= 0x8000 {
            return addr as usize & (if self.prg_banks > 1 { 0x7FFF } else { 0x3FFF });
        }
        addr as usize
    }

    fn map_cpu_write(&self, addr: u16) -> usize {
       if addr >= 0x8000 {
            return addr as usize & (if self.prg_banks > 1 { 0x7FFF } else { 0x3FFF });
        }
        addr as usize
    }

    fn map_ppu_read(&self, addr: u16) -> usize {
        addr as usize
    }

    fn map_ppu_write(&self, addr: u16) -> usize {
        addr as usize
    }
}
