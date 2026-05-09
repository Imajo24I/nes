use crate::bus::Bus;
use crate::cpu::Cpu;
use std::cell::RefCell;
use std::rc::Rc;

pub struct System {
    cpu: Cpu,
    bus: Rc<RefCell<Bus>>,

    clock_counter: usize,
}

impl System {
    pub fn insert_cartridge(&mut self) {
        todo!()
    }

    pub fn reset(&mut self) {
        self.clock_counter = 0;
    }

    pub fn clock() {
        todo!()
    }
}
