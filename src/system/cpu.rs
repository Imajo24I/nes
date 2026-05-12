use std::cell::RefCell;
use std::rc::Rc;

#[cfg(not(feature = "test_cpu"))]
use crate::system::bus::Bus;
#[cfg(feature = "test_cpu")]
use crate::system::cpu::tests::Bus;
#[cfg(feature = "test_cpu")]
pub mod tests;

mod instructions;

pub struct Cpu {
    pc: u16,
    x_reg: u8,
    y_reg: u8,
    a_reg: u8,
    s_reg: u8,
    status: u8,

    cycles: u8,
    halted: bool,
    bus: Rc<RefCell<Bus>>,
}

impl Cpu {
    pub fn new(bus: Rc<RefCell<Bus>>) -> Self {
        Self {
            pc: 0,
            x_reg: 0,
            y_reg: 0,
            a_reg: 0,
            s_reg: 0xFF,
            status: 0b00100100,

            cycles: 0,
            halted: false,
            bus,
        }
    }
}

impl Cpu {
    pub fn tick(&mut self) {
        if self.halted {
            return;
        }

        if self.cycles == 0 {
            let opcode = self.read(self.pc);
            self.pc = self.pc.wrapping_add(1);

            let instruction = instructions::INSTRUCTIONS[opcode as usize];

            self.cycles = instruction.cycles;
            instruction.execute(self);
        }

        self.cycles -= 1;
    }

    fn read(&self, addr: u16) -> u8 {
        self.bus.borrow().cpu_read(addr)
    }

    fn write(&mut self, addr: u16, data: u8) {
        self.bus.borrow_mut().cpu_write(addr, data);
    }

    fn enable_flag(&mut self, flag: StatusFlag) {
        self.status |= 1 << flag as u8;
    }

    fn disable_flag(&mut self, flag: StatusFlag) {
        self.status &= !(1 << flag as u8);
    }

    fn set_flag(&mut self, flag: StatusFlag, enable: bool) {
        if enable {
            self.enable_flag(flag);
        } else {
            self.disable_flag(flag);
        }
    }

    fn read_flag(&self, flag: StatusFlag) -> bool {
        ((self.status >> flag as u8) & 1) == 1
    }

    fn push_stack(&mut self, data: u8) {
        self.write(0x0100 | self.s_reg as u16, data);
        self.s_reg = self.s_reg.wrapping_sub(1);
    }

    fn pull_stack(&mut self) -> u8 {
        self.s_reg = self.s_reg.wrapping_add(1);
        self.read(0x0100 | self.s_reg as u16)
    }
}

#[allow(dead_code)]
enum StatusFlag {
    Carry = 0,
    Zero = 1,
    InterruptDisable = 2,
    Decimal = 3,
    Break = 4,
    Unused = 5,
    Overflow = 6,
    Negative = 7,
}
