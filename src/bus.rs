pub struct Bus {}

impl Default for Bus {
    fn default() -> Self {
        Self {}
    }
}

impl Bus {
    pub fn read(&self, addr: u16) -> u8 {
        todo!()
    }

    pub fn write(&mut self, addr: u16, data: u8) {
        todo!()
    }
}
