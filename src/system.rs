use crate::cpu::Cpu;
use anyhow::Result;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

#[cfg(not(feature = "test_cpu"))]
use crate::bus::Bus;
#[cfg(feature = "test_cpu")]
use crate::cpu::tests::Bus;

pub struct System {
    cpu: Cpu,
    bus: Rc<RefCell<Bus>>,

    clock_counter: usize,
}

impl System {
    pub fn new(filepath: &Path) -> Result<Self> {
        let bus = Rc::new(RefCell::new(Bus::new(filepath)?));

        Ok(Self {
            cpu: Cpu::new(bus.clone()),
            bus,
            clock_counter: 0,
        })
    }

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
