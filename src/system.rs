use anyhow::Result;
use cpu::Cpu;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

#[cfg(not(feature = "test_cpu"))]
use bus::Bus;
#[cfg(feature = "test_cpu")]
use cpu::tests::Bus;

mod cartridge;
mod cpu;
mod ppu;
mod bus;
mod mapper;

pub struct System {
    cpu: Cpu,
    bus: Rc<RefCell<Bus>>,

    clock_counter: usize,
    filepath: PathBuf,
}

impl System {
    pub fn new(filepath: PathBuf) -> Result<Self> {
        let bus = Rc::new(RefCell::new(Bus::new(&*filepath)?));

        Ok(Self {
            cpu: Cpu::new(bus.clone()),
            bus,
            clock_counter: 0,
            filepath: filepath.to_path_buf(),
        })
    }

    pub fn reset(&mut self) -> Result<()> {
        self.clock_counter = 0;
        self.bus = Rc::new(RefCell::new(Bus::new(&*self.filepath)?));
        self.cpu = Cpu::new(self.bus.clone());
        Ok(())
    }

    pub fn clock() {
        todo!()
    }
}
