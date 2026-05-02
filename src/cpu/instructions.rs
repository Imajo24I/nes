use crate::cpu::instructions::AddressingMode::*;
use crate::cpu::{Cpu, StatusFlag};

type I = Instruction;

#[rustfmt::skip]
pub const INSTRUCTIONS: [Instruction; 256] = [
    //    0                                 1                                 2                                3                                 4                                 5                                 6                                7                                 8                               9                                 A                                      B                                 C                                 D                                 E                                F
    /*0*/ I::new(7, Implied, brk),   I::new(6, IndirectX, ora), I::new(11, Implied, kil),  I::new(8, IndirectX, slo), I::new(3, ZeroPage, nop),  I::new(3, ZeroPage, ora),  I::new(5, ZeroPage, asl),  I::new(5, ZeroPage, slo),  I::new(3, Implied, php), I::new(2, Immediate, ora), I::new(2, Accumulator, acc_asl), I::new(2, Immediate, anc), I::new(4, Absolute, nop),  I::new(4, Absolute, ora),  I::new(6, Absolute, asl),  I::new(6, Absolute, slo),
    /*1*/ I::new(2, Relative, bpl),  I::new(5, IndirectY, ora), I::new(11, Implied, kil),  I::new(8, IndirectY, slo), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, ora), I::new(6, ZeroPageX, asl), I::new(6, ZeroPageX, slo), I::new(2, Implied, clc), I::new(4, AbsoluteY, ora), I::new(2, Implied, nop),         I::new(7, AbsoluteY, slo), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, ora), I::new(7, AbsoluteX, asl), I::new(7, AbsoluteX, slo),
    /*2*/ I::new(6, Absolute, jsr),  I::new(6, IndirectX, and), I::new(11, Implied, kil),  I::new(8, IndirectX, rla), I::new(3, ZeroPage, bit),  I::new(3, ZeroPage, and),  I::new(5, ZeroPage, rol),  I::new(5, ZeroPage, rla),  I::new(4, Implied, plp), I::new(2, Immediate, and), I::new(2, Accumulator, acc_rol), I::new(2, Immediate, anc), I::new(4, Absolute, bit),  I::new(4, Absolute, and),  I::new(6, Absolute, rol),  I::new(6, Absolute, rla),
    /*3*/ I::new(2, Relative, bmi),  I::new(5, IndirectY, and), I::new(11, Implied, kil),  I::new(8, IndirectY, rla), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, and), I::new(6, ZeroPageX, rol), I::new(6, ZeroPageX, rla), I::new(2, Implied, sec), I::new(4, AbsoluteY, and), I::new(2, Implied, nop),         I::new(7, AbsoluteY, rla), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, and), I::new(7, AbsoluteX, rol), I::new(7, AbsoluteX, rla),
    /*4*/ I::new(6, Implied, rti),   I::new(6, IndirectX, eor), I::new(11, Implied, kil),  I::new(8, IndirectX, sre), I::new(3, ZeroPage, nop),  I::new(3, ZeroPage, eor),  I::new(5, ZeroPage, lsr),  I::new(5, ZeroPage, sre),  I::new(3, Implied, pha), I::new(2, Immediate, eor), I::new(2, Accumulator, acc_lsr), I::new(2, Immediate, alr), I::new(3, Absolute, jmp),  I::new(4, Absolute, eor),  I::new(6, Absolute, lsr),  I::new(6, Absolute, sre),
    /*5*/ I::new(2, Relative, bvc),  I::new(5, IndirectY, eor), I::new(11, Implied, kil),  I::new(8, IndirectY, sre), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, eor), I::new(6, ZeroPageX, lsr), I::new(6, ZeroPageX, sre), I::new(2, Implied, cli), I::new(4, AbsoluteY, eor), I::new(2, Implied, nop),         I::new(7, AbsoluteY, sre), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, eor), I::new(7, AbsoluteX, lsr), I::new(7, AbsoluteX, sre),
    /*6*/ I::new(6, Implied, rts),   I::new(6, IndirectX, adc), I::new(11, Implied, kil),  I::new(8, IndirectX, rra), I::new(3, ZeroPage, nop),  I::new(3, ZeroPage, adc),  I::new(5, ZeroPage, ror),  I::new(5, ZeroPage, rra),  I::new(4, Implied, pla), I::new(2, Immediate, adc), I::new(2, Accumulator, acc_ror), I::new(2, Immediate, arr), I::new(5, Indirect, jmp),  I::new(4, Absolute, adc),  I::new(6, Absolute, ror),  I::new(6, Absolute, rra),
    /*7*/ I::new(2, Relative, bvs),  I::new(5, IndirectY, adc), I::new(11, Implied, kil),  I::new(8, IndirectY, rra), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, adc), I::new(6, ZeroPageX, ror), I::new(6, ZeroPageX, rra), I::new(2, Implied, sei), I::new(4, AbsoluteY, adc), I::new(2, Implied, nop),         I::new(7, AbsoluteY, rra), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, adc), I::new(7, AbsoluteX, ror), I::new(7, AbsoluteX, rra),
    /*8*/ I::new(2, Immediate, nop), I::new(6, IndirectX, sta), I::new(2, Immediate, nop), I::new(6, IndirectX, sax), I::new(3, ZeroPage, sty),  I::new(3, ZeroPage, sta),  I::new(3, ZeroPage, stx),  I::new(3, ZeroPage, sax),  I::new(2, Implied, dey), I::new(2, Immediate, nop), I::new(2, Implied, txa),         I::new(2, Immediate, ane), I::new(4, Absolute, sty),  I::new(4, Absolute, sta),  I::new(4, Absolute, stx),  I::new(4, Absolute, sax),
    /*9*/ I::new(2, Relative, bcc),  I::new(6, IndirectY, sta), I::new(11, Implied, kil),  I::new(6, IndirectY, ahx), I::new(4, ZeroPageX, sty), I::new(4, ZeroPageX, sta), I::new(4, ZeroPageY, stx), I::new(4, ZeroPageY, sax), I::new(2, Implied, tya), I::new(5, AbsoluteY, sta), I::new(2, Implied, txs),         I::new(5, AbsoluteY, tas), I::new(5, AbsoluteX, shy), I::new(5, AbsoluteX, sta), I::new(5, AbsoluteY, shx), I::new(5, AbsoluteY, ahx),
    /*A*/ I::new(2, Immediate, ldy), I::new(6, IndirectX, lda), I::new(2, Immediate, ldx), I::new(6, IndirectX, lax), I::new(3, ZeroPage, ldy),  I::new(3, ZeroPage, lda),  I::new(3, ZeroPage, ldx),  I::new(3, ZeroPage, lax),  I::new(2, Implied, tay), I::new(2, Immediate, lda), I::new(2, Implied, tax),         I::new(2, Immediate, lxa), I::new(4, Absolute, ldy),  I::new(4, Absolute, lda),  I::new(4, Absolute, ldx),  I::new(4, Absolute, lax),
    /*B*/ I::new(2, Relative, bcs),  I::new(5, IndirectY, lda), I::new(11, Implied, kil),  I::new(5, IndirectY, lax), I::new(4, ZeroPageX, ldy), I::new(4, ZeroPageX, lda), I::new(4, ZeroPageY, ldx), I::new(4, ZeroPageY, lax), I::new(2, Implied, clv), I::new(4, AbsoluteY, lda), I::new(2, Implied, tsx),         I::new(4, AbsoluteY, las), I::new(4, AbsoluteX, ldy), I::new(4, AbsoluteX, lda), I::new(4, AbsoluteY, ldx), I::new(4, AbsoluteY, lax),
    /*C*/ I::new(2, Immediate, cpy), I::new(6, IndirectX, cmp), I::new(2, Immediate, nop), I::new(8, IndirectX, dcp), I::new(3, ZeroPage, cpy),  I::new(3, ZeroPage, cmp),  I::new(5, ZeroPage, dec),  I::new(5, ZeroPage, dcp),  I::new(2, Implied, iny), I::new(2, Immediate, cmp), I::new(2, Implied, dex),         I::new(2, Immediate, axs), I::new(4, Absolute, cpy),  I::new(4, Absolute, cmp),  I::new(6, Absolute, dec),  I::new(6, Absolute, dcp),
    /*D*/ I::new(2, Relative, bne),  I::new(5, IndirectY, cmp), I::new(11, Implied, kil),  I::new(8, IndirectY, dcp), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, cmp), I::new(6, ZeroPageX, dec), I::new(6, ZeroPageX, dcp), I::new(2, Implied, cld), I::new(4, AbsoluteY, cmp), I::new(2, Implied, nop),         I::new(7, AbsoluteY, dcp), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, cmp), I::new(7, AbsoluteX, dec), I::new(7, AbsoluteX, dcp),
    /*E*/ I::new(2, Immediate, cpx), I::new(6, IndirectX, sbc), I::new(2, Immediate, nop), I::new(8, IndirectX, isc), I::new(3, ZeroPage, cpx),  I::new(3, ZeroPage, sbc),  I::new(5, ZeroPage, inc),  I::new(5, ZeroPage, isc),  I::new(2, Implied, inx), I::new(2, Immediate, sbc), I::new(2, Implied, nop),         I::new(2, Immediate, sbc), I::new(4, Absolute, cpx),  I::new(4, Absolute, sbc),  I::new(6, Absolute, inc),  I::new(6, Absolute, isc),
    /*F*/ I::new(2, Relative, beq),  I::new(5, IndirectY, sbc), I::new(11, Implied, kil),  I::new(8, IndirectY, isc), I::new(4, ZeroPageX, nop), I::new(4, ZeroPageX, sbc), I::new(6, ZeroPageX, inc), I::new(6, ZeroPageX, isc), I::new(2, Implied, sed), I::new(4, AbsoluteY, sbc), I::new(2, Implied, nop),         I::new(7, AbsoluteY, isc), I::new(4, AbsoluteX, nop), I::new(4, AbsoluteX, sbc), I::new(7, AbsoluteX, inc), I::new(7, AbsoluteX, isc),
];

#[derive(Clone, Copy)]
pub struct Instruction {
    pub cycles: u8,
    addressing_mode: AddressingMode,
    execute: fn(&mut Cpu, AddressingMode),
}

impl Instruction {
    const fn new(
        cycles: u8,
        addressing_mode: AddressingMode,
        execute: fn(&mut Cpu, AddressingMode),
    ) -> Self {
        Self {
            cycles,
            addressing_mode,
            execute,
        }
    }

    pub fn execute(&self, cpu: &mut Cpu) {
        (self.execute)(cpu, self.addressing_mode)
    }
}

#[derive(Clone, Copy)]
pub enum AddressingMode {
    Implied,
    Accumulator,
    Immediate,
    Relative,
    Absolute,
    AbsoluteY,
    AbsoluteX,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Indirect,
    IndirectX,
    IndirectY,
}

impl AddressingMode {
    pub fn get(&self, cpu: &mut Cpu) -> (u16, bool) {
        match &self {
            Implied => (0, false),
            Accumulator => (0, false),
            Immediate => {
                cpu.pc = cpu.pc.wrapping_add(1);
                (cpu.pc.wrapping_sub(1), false)
            }
            Relative => {
                // Both conversions are needed
                let offset = cpu.read(cpu.pc) as i8 as i32;
                cpu.pc = cpu.pc.wrapping_add(1);
                let addr = ((cpu.pc as i32) + offset).rem_euclid(u16::MAX as i32 + 1) as u16;

                (addr, page_crossed(cpu.pc, addr))
            }
            Absolute => {
                let addr = read_word(cpu, cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(2);
                (addr, false)
            }
            AbsoluteY => {
                let abs_addr = read_word(cpu, cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(2);

                let addr = abs_addr.wrapping_add(cpu.y_reg as u16);
                (addr, page_crossed(abs_addr, addr))
            }
            AbsoluteX => {
                let abs_addr = read_word(cpu, cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(2);

                let addr = abs_addr.wrapping_add(cpu.x_reg as u16);
                (addr, page_crossed(abs_addr, addr))
            }
            ZeroPage => {
                let addr = cpu.read(cpu.pc) as u16;
                cpu.pc = cpu.pc.wrapping_add(1);
                (addr, false)
            }
            ZeroPageX => {
                let addr = cpu.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                (addr.wrapping_add(cpu.x_reg) as u16, false)
            }
            ZeroPageY => {
                let addr = cpu.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                (addr.wrapping_add(cpu.y_reg) as u16, false)
            }
            Indirect => {
                let indirect_addr = read_word(cpu, cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(2);

                // If the 2nd byte crosses page, wrap around due to a nes cpu bug
                let addr = if (indirect_addr & 0xFF) != 0xFF {
                    read_word(cpu, indirect_addr)
                } else {
                    ((cpu.read(indirect_addr & 0xFF00) as u16) << 8)
                        + cpu.read(indirect_addr) as u16
                };

                (addr, false)
            }
            IndirectX => {
                let zp_addr = cpu.read(cpu.pc).wrapping_add(cpu.x_reg);
                cpu.pc = cpu.pc.wrapping_add(1);
                (read_zp_word(cpu, zp_addr), false)
            }
            IndirectY => {
                let zp_addr = cpu.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);

                let abs_addr = read_zp_word(cpu, zp_addr);
                let addr = abs_addr.wrapping_add(cpu.y_reg as u16);

                (addr, page_crossed(abs_addr, addr))
            }
        }
    }
}

/// Has a page been crossed between the two addresses
#[inline]
fn page_crossed(lhs: u16, rhs: u16) -> bool {
    (lhs & 0xFF00) != (rhs & 0xFF00)
}

/// Read a little-endian encoded 16 bit value (word)
#[inline]
fn read_word(cpu: &mut Cpu, addr: u16) -> u16 {
    ((cpu.read(addr.wrapping_add(1)) as u16) << 8) + cpu.read(addr) as u16
}

/// Read a little-endian encoded 16 bit value (word) from zero page
#[inline]
fn read_zp_word(cpu: &mut Cpu, addr: u8) -> u16 {
    ((cpu.read(addr.wrapping_add(1) as u16) as u16) << 8) + cpu.read(addr as u16) as u16
}

/// Set the zero and negative status flags according to `value == 0` and `(value & 0x80) != 0`
#[inline]
fn set_zn_flags(cpu: &mut Cpu, value: u8) {
    cpu.set_flag(StatusFlag::Zero, value == 0);
    cpu.set_flag(StatusFlag::Negative, (value & 0x80) != 0);
}

/// Helper for branching instructions
#[inline]
fn branch(cpu: &mut Cpu, mode: AddressingMode, branch: bool) {
    if branch {
        cpu.cycles += 1;
        let (addr, crossed) = mode.get(cpu);
        if crossed {
            cpu.cycles += 1
        }
        cpu.pc = addr;
    } else {
        cpu.pc = cpu.pc.wrapping_add(1);
    }
}

/// Branch if Plus
fn bpl(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, !cpu.read_flag(StatusFlag::Negative));
}

/// Branch if Minus
fn bmi(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, cpu.read_flag(StatusFlag::Negative));
}

/// Branch if Overflow Clear
fn bvc(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, !cpu.read_flag(StatusFlag::Overflow))
}

/// Branch if Overflow Set
fn bvs(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, cpu.read_flag(StatusFlag::Overflow))
}

/// Branch if Carry Clear
fn bcc(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, !cpu.read_flag(StatusFlag::Carry))
}

/// Branch if Carry Set
fn bcs(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, cpu.read_flag(StatusFlag::Carry))
}

/// Branch if Not Equal
fn bne(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, !cpu.read_flag(StatusFlag::Zero));
}

/// Branch if Equal
fn beq(cpu: &mut Cpu, mode: AddressingMode) {
    branch(cpu, mode, cpu.read_flag(StatusFlag::Zero));
}

/// Jump
fn jmp(cpu: &mut Cpu, mode: AddressingMode) {
    cpu.pc = mode.get(cpu).0;
}

/// Jump to Subroutine
fn jsr(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;

    let pc = cpu.pc.wrapping_sub(1);
    cpu.push_stack((pc >> 8) as u8);
    cpu.push_stack(pc as u8);

    cpu.pc = addr;
}

/// Return from Subroutine
fn rts(cpu: &mut Cpu, _: AddressingMode) {
    let low = cpu.pull_stack();
    let high = cpu.pull_stack();
    cpu.pc = (((high as u16) << 8) + low as u16).wrapping_add(1);
}

/// Break (software IRQ)
fn brk(cpu: &mut Cpu, _: AddressingMode) {
    cpu.pc = cpu.pc.wrapping_add(1);
    cpu.push_stack((cpu.pc >> 8) as u8);
    cpu.push_stack(cpu.pc as u8);

    cpu.push_stack(cpu.status | (1 << StatusFlag::Break as u8));
    cpu.enable_flag(StatusFlag::InterruptDisable);

    cpu.pc = read_word(cpu, 0xFFFE);
}

/// Return from Interrupt
fn rti(cpu: &mut Cpu, _: AddressingMode) {
    // Ignore break flag and enable Unused Flag
    cpu.status = cpu.pull_stack() & 0b11101111 | 0b00100000;

    let low = cpu.pull_stack();
    let high = cpu.pull_stack();
    cpu.pc = ((high as u16) << 8) + low as u16;
}

/// Push Processor Status
fn php(cpu: &mut Cpu, _: AddressingMode) {
    cpu.push_stack(cpu.status | (1 << StatusFlag::Break as u8));
}

/// Pull Processor Status
fn plp(cpu: &mut Cpu, _: AddressingMode) {
    // Ignore break flag and enable Unused Flag
    cpu.status = cpu.pull_stack() & 0b11101111 | 0b00100000;
}

/// Push A
fn pha(cpu: &mut Cpu, _: AddressingMode) {
    cpu.push_stack(cpu.a_reg);
}

/// Increment Memory
fn inc(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let result = cpu.read(addr).wrapping_add(1);

    set_zn_flags(cpu, result);
    cpu.write(addr, result);
}

/// Decrement Memory
fn dec(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let result = cpu.read(addr).wrapping_sub(1);

    set_zn_flags(cpu, result);
    cpu.write(addr, result);
}

/// Pull A
fn pla(cpu: &mut Cpu, _: AddressingMode) {
    cpu.a_reg = cpu.pull_stack();

    set_zn_flags(cpu, cpu.a_reg);
}

/// Store A
fn sta(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    cpu.write(addr, cpu.a_reg);
}

/// Load A
fn lda(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }
    cpu.a_reg = cpu.read(addr);

    set_zn_flags(cpu, cpu.a_reg);
}

/// Store Y
fn sty(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    cpu.write(addr, cpu.y_reg);
}

/// Load Y
fn ldy(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }
    cpu.y_reg = cpu.read(addr);

    set_zn_flags(cpu, cpu.y_reg);
}

/// Increment Y
fn iny(cpu: &mut Cpu, _: AddressingMode) {
    cpu.y_reg = cpu.y_reg.wrapping_add(1);
    set_zn_flags(cpu, cpu.y_reg);
}

/// Decrement Y
fn dey(cpu: &mut Cpu, _: AddressingMode) {
    cpu.y_reg = cpu.y_reg.wrapping_sub(1);
    set_zn_flags(cpu, cpu.y_reg);
}

/// Store X
fn stx(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    cpu.write(addr, cpu.x_reg);
}

/// Load X
fn ldx(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }
    cpu.x_reg = cpu.read(addr);

    set_zn_flags(cpu, cpu.x_reg);
}

/// Increment X
fn inx(cpu: &mut Cpu, _: AddressingMode) {
    cpu.x_reg = cpu.x_reg.wrapping_add(1);
    set_zn_flags(cpu, cpu.x_reg);
}

/// Decrement X
fn dex(cpu: &mut Cpu, _: AddressingMode) {
    cpu.x_reg = cpu.x_reg.wrapping_sub(1);
    set_zn_flags(cpu, cpu.x_reg);
}

/// Transfer X to A
fn txa(cpu: &mut Cpu, _: AddressingMode) {
    cpu.a_reg = cpu.x_reg;
    set_zn_flags(cpu, cpu.a_reg);
}

/// Transfer X to Stack Pointer
fn txs(cpu: &mut Cpu, _: AddressingMode) {
    cpu.s_reg = cpu.x_reg;
}

/// Transfer Stack Pointer to X
fn tsx(cpu: &mut Cpu, _: AddressingMode) {
    cpu.x_reg = cpu.s_reg;
    set_zn_flags(cpu, cpu.x_reg);
}

/// Transfer Y to A
fn tya(cpu: &mut Cpu, _: AddressingMode) {
    cpu.a_reg = cpu.y_reg;
    set_zn_flags(cpu, cpu.a_reg);
}

/// Transfer A to X
fn tax(cpu: &mut Cpu, _: AddressingMode) {
    cpu.x_reg = cpu.a_reg;
    set_zn_flags(cpu, cpu.x_reg);
}

/// Transfer A to Y
fn tay(cpu: &mut Cpu, _: AddressingMode) {
    cpu.y_reg = cpu.a_reg;
    set_zn_flags(cpu, cpu.y_reg);
}

/// Helper function for compare instructions
fn compare(cpu: &mut Cpu, mode: AddressingMode, reg: u8) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }
    let value = cpu.read(addr);
    let result = reg.wrapping_sub(cpu.read(addr));

    cpu.set_flag(StatusFlag::Carry, reg >= value);
    set_zn_flags(cpu, result);
}

/// Compare A
fn cmp(cpu: &mut Cpu, mode: AddressingMode) {
    compare(cpu, mode, cpu.a_reg);
}

/// Compare X
fn cpx(cpu: &mut Cpu, mode: AddressingMode) {
    compare(cpu, mode, cpu.x_reg)
}

/// Compare Y
fn cpy(cpu: &mut Cpu, mode: AddressingMode) {
    compare(cpu, mode, cpu.y_reg)
}

/// Helper function for ADC- and SBC-like instructions
fn add(cpu: &mut Cpu, value: u8) {
    let result = value as u16 + cpu.a_reg as u16 + cpu.read_flag(StatusFlag::Carry) as u16;
    cpu.set_flag(StatusFlag::Carry, result > 0xFF);

    let result = result as u8;
    set_zn_flags(cpu, result);
    cpu.set_flag(
        StatusFlag::Overflow,
        ((cpu.a_reg ^ result) & (result ^ value) & 0x80) != 0,
    );

    cpu.a_reg = result;
}

/// Add with Carry
fn adc(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }
    add(cpu, cpu.read(addr));
}

/// Subtract with Carry
fn sbc(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }

    add(cpu, !cpu.read(addr));
}

/// Bitwise And
fn and(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }

    cpu.a_reg &= cpu.read(addr);
    set_zn_flags(cpu, cpu.a_reg);
}

/// Bitwise OR
fn ora(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }

    cpu.a_reg |= cpu.read(addr);
    set_zn_flags(cpu, cpu.a_reg);
}

/// Bitwise Exclusive OR
fn eor(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1
    }

    cpu.a_reg ^= cpu.read(addr);
    set_zn_flags(cpu, cpu.a_reg);
}

/// Bit Test
fn bit(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    cpu.set_flag(StatusFlag::Zero, (cpu.a_reg & value) == 0);
    cpu.set_flag(StatusFlag::Negative, (value & 0x80) != 0);
    cpu.set_flag(StatusFlag::Overflow, ((value >> 6) & 1) == 1);
}

/// Rotate Left
fn rol(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    let result = (value << 1) | (cpu.read_flag(StatusFlag::Carry) as u8);

    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);
    set_zn_flags(cpu, result);

    cpu.write(addr, result);
}

/// Rotate Left with A register
fn acc_rol(cpu: &mut Cpu, _: AddressingMode) {
    let value = cpu.a_reg;

    let result = (value << 1) | (cpu.read_flag(StatusFlag::Carry) as u8);

    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);
    set_zn_flags(cpu, result);

    cpu.a_reg = result;
}

/// Rotate Right
fn ror(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    let result = (value >> 1) | ((cpu.read_flag(StatusFlag::Carry) as u8) << 7);

    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    set_zn_flags(cpu, result);

    cpu.write(addr, result)
}

/// Rotate Right with A register
fn acc_ror(cpu: &mut Cpu, _: AddressingMode) {
    let value = cpu.a_reg;

    let result = (value >> 1) | ((cpu.read_flag(StatusFlag::Carry) as u8) << 7);

    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    set_zn_flags(cpu, result);

    cpu.a_reg = result;
}

/// Arithmetic Shift Left
fn asl(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);
    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);

    let result = value << 1;
    set_zn_flags(cpu, result);

    cpu.write(addr, result);
}

/// Arithmetic Shift Left with A register
fn acc_asl(cpu: &mut Cpu, _: AddressingMode) {
    let value = cpu.a_reg;
    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);

    let result = value << 1;
    set_zn_flags(cpu, result);

    cpu.a_reg = result;
}

/// Logical Shift Right
fn lsr(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);
    let result = value >> 1;

    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    cpu.set_flag(StatusFlag::Zero, result == 0);
    cpu.disable_flag(StatusFlag::Negative);
    cpu.write(addr, result);
}

/// Logical Shift Right with A register
fn acc_lsr(cpu: &mut Cpu, _: AddressingMode) {
    let value = cpu.a_reg;
    let result = value >> 1;

    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    cpu.set_flag(StatusFlag::Zero, result == 0);
    cpu.disable_flag(StatusFlag::Negative);
    cpu.a_reg = result;
}

/// Set Carry
fn sec(cpu: &mut Cpu, _: AddressingMode) {
    cpu.enable_flag(StatusFlag::Carry);
}

/// Clear Carry
fn clc(cpu: &mut Cpu, _: AddressingMode) {
    cpu.disable_flag(StatusFlag::Carry);
}

/// Set Interrupt Disable
fn sei(cpu: &mut Cpu, _: AddressingMode) {
    cpu.enable_flag(StatusFlag::InterruptDisable);
}

/// Clear Interrupt Disable
fn cli(cpu: &mut Cpu, _: AddressingMode) {
    cpu.disable_flag(StatusFlag::InterruptDisable);
}

/// Clear Overflow
fn clv(cpu: &mut Cpu, _: AddressingMode) {
    cpu.disable_flag(StatusFlag::Overflow);
}

/// Set Decimal
fn sed(cpu: &mut Cpu, _: AddressingMode) {
    cpu.enable_flag(StatusFlag::Decimal);
}

/// Clear Decimal
fn cld(cpu: &mut Cpu, _: AddressingMode) {
    cpu.disable_flag(StatusFlag::Decimal);
}

/// No Operation + Illegal Instruction NOPs
fn nop(cpu: &mut Cpu, mode: AddressingMode) {
    let (_, crossed) = mode.get(cpu);
    if crossed {
        cpu.cycles += 1;
    }
}

/// Illegal Instruction - Halt CPU until the system is reset
fn kil(cpu: &mut Cpu, _: AddressingMode) {
    cpu.halted = true;
}

/// Illegal Instruction - ASL + ORA
fn slo(cpu: &mut Cpu, mode: AddressingMode) {
    // ASL
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);
    let result = value << 1;
    cpu.write(addr, result);

    // ORA
    cpu.a_reg |= result;
    set_zn_flags(cpu, cpu.a_reg);
}

/// Illegal Instruction - AND + C = N
fn anc(cpu: &mut Cpu, mode: AddressingMode) {
    and(cpu, mode);
    cpu.set_flag(StatusFlag::Carry, cpu.read_flag(StatusFlag::Negative))
}

/// Illegal Instruction - ROL + AND
fn rla(cpu: &mut Cpu, mode: AddressingMode) {
    // ROL
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    let result = (value << 1) | (cpu.read_flag(StatusFlag::Carry) as u8);
    cpu.set_flag(StatusFlag::Carry, (value & 0x80) != 0);
    cpu.write(addr, result);

    // AND
    cpu.a_reg &= result;
    set_zn_flags(cpu, cpu.a_reg);
}

/// Illegal Instruction - LSR + EOR
fn sre(cpu: &mut Cpu, mode: AddressingMode) {
    // LSR
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    let result = value >> 1;
    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    cpu.write(addr, result);

    // EOR
    cpu.a_reg ^= result;
    set_zn_flags(cpu, cpu.a_reg);
}

/// Illegal Instruction - AND + LSR
fn alr(cpu: &mut Cpu, mode: AddressingMode) {
    // AND
    let addr = mode.get(cpu).0;
    cpu.a_reg &= cpu.read(addr);

    // LSR
    cpu.set_flag(StatusFlag::Carry, (cpu.a_reg & 1) == 1);
    cpu.a_reg >>= 1;

    cpu.set_flag(StatusFlag::Zero, cpu.a_reg == 0);
    cpu.disable_flag(StatusFlag::Negative);
}

/// Illegal Instruction - ROR + ADC
fn rra(cpu: &mut Cpu, mode: AddressingMode) {
    // ROR
    let addr = mode.get(cpu).0;
    let value = cpu.read(addr);

    let result = (value >> 1) | ((cpu.read_flag(StatusFlag::Carry) as u8) << 7);
    cpu.set_flag(StatusFlag::Carry, (value & 1) == 1);
    cpu.write(addr, result);

    // ADC
    add(cpu, result);
}

/// Illegal Instruction - AND + ROR
fn arr(cpu: &mut Cpu, mode: AddressingMode) {
    // AND
    let addr = mode.get(cpu).0;
    cpu.a_reg &= cpu.read(addr);

    // ROR
    cpu.a_reg = (cpu.a_reg >> 1) | ((cpu.read_flag(StatusFlag::Carry) as u8) << 7);

    cpu.set_flag(StatusFlag::Carry, ((cpu.a_reg >> 6) & 1) != 0);
    set_zn_flags(cpu, cpu.a_reg);
    cpu.set_flag(
        StatusFlag::Overflow,
        (((cpu.a_reg >> 6) ^ (cpu.a_reg >> 5)) & 1) != 0,
    );
}

/// Illegal Instruction - Store A & X
fn sax(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    cpu.write(addr, cpu.a_reg & cpu.x_reg);
}

/// Illegal Instruction - Store A & X & (High Byte of Address + 1)
fn ahx(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);

    if crossed {
         // This instruction has some inconsistent and weird behaviour and page crosses
        let result = cpu.a_reg & cpu.x_reg & ((addr >> 8) as u8);
        cpu.write((addr & 0xFF) | (result as u16) << 8, result);
    } else {
        let result = cpu.a_reg & cpu.x_reg & (((addr >> 8) as u8).wrapping_add(1));
        cpu.write(addr, result);
    }
}

/// Illegal Instruction - Set Stack Pointer to A & X + Store Stack Pointer & (High Byte of Address + 1)
fn tas(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    cpu.s_reg = cpu.a_reg & cpu.x_reg;

    if crossed {
         // This instruction has some inconsistent and weird behaviour and page crosses
        let result = cpu.s_reg & ((addr >> 8) as u8);
        cpu.write((addr & 0xFF) | (result as u16) << 8, result);
    } else {
        let result = cpu.s_reg & ((addr >> 8) as u8).wrapping_add(1);
        cpu.write(addr, result);
    }
}

/// Illegal Instruction - Store Y & (High Byte of Address + 1)
fn shy(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);

    if crossed {
        // This instruction has some inconsistent and weird behaviour and page crosses
        let result = (addr >> 8) as u8 & cpu.y_reg;
        cpu.write((addr & 0xFF) | (result as u16) << 8, result);
    } else {
        let result = (addr >> 8).wrapping_add(1) as u8 & cpu.y_reg;
        cpu.write(addr, result);
    }
}

/// Illegal Instruction - Store Y & (High Byte of Address + 1)
fn shx(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    if crossed {
        // This instruction has some inconsistent and weird behaviour and page crosses
        let result = (addr >> 8) as u8 & cpu.x_reg;
        cpu.write((addr & 0xFF) | (result as u16) << 8, result);
    } else {
        let result = (addr >> 8).wrapping_add(1) as u8 & cpu.x_reg;
        cpu.write(addr, result);
    }
}

/// Illegal Instruction - Do some stuff
fn ane(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    cpu.a_reg = (cpu.a_reg | 0xEE) & cpu.x_reg & cpu.read(addr);
    set_zn_flags(cpu, cpu.a_reg);
}

/// Illegal Instruction - Load A and X
fn lax(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    let value = cpu.read(addr);
    if crossed {
        cpu.cycles += 1
    }


    cpu.a_reg = value;
    cpu.x_reg = value;
    set_zn_flags(cpu, value);
}

/// Illegal Instruction - Set A and X to (A | 0xEE) & value
fn lxa(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let result = (cpu.a_reg | 0xEE) & cpu.read(addr);

    cpu.a_reg = result;
    cpu.x_reg = result;
    set_zn_flags(cpu, result);
}

/// Illegal Instruction - Load A, X, S as S & value
fn las(cpu: &mut Cpu, mode: AddressingMode) {
    let (addr, crossed) = mode.get(cpu);
    let value = cpu.read(addr);
    if crossed {
        cpu.cycles += 1
    }

    let result = value & cpu.s_reg;
    cpu.a_reg = result;
    cpu.x_reg = result;
    cpu.s_reg = result;
    set_zn_flags(cpu, result);
}

/// Illegal Instruction - DEC + CMP
fn dcp(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let result = cpu.read(addr).wrapping_sub(1);
    cpu.write(addr, result);

    // CMP
    let value = result;
    let result = cpu.a_reg.wrapping_sub(value);

    cpu.set_flag(StatusFlag::Carry, cpu.a_reg >= value);
    cpu.set_flag(StatusFlag::Zero, cpu.a_reg == value);
    cpu.set_flag(StatusFlag::Negative, (result & 0x80) != 0);
}

/// Illegal Instruction - CMP + DEX
fn axs(cpu: &mut Cpu, mode: AddressingMode) {
    let addr = mode.get(cpu).0;
    let result = (cpu.a_reg & cpu.x_reg).wrapping_sub(cpu.read(addr));

    cpu.set_flag(StatusFlag::Carry, (cpu.a_reg & cpu.x_reg) >= result);
    set_zn_flags(cpu, result);
    cpu.x_reg = result;
}

/// Illegal Instruction - INC + SBC
fn isc(cpu: &mut Cpu, mode: AddressingMode) {
    // INC
    let addr = mode.get(cpu).0;
    let result = cpu.read(addr).wrapping_add(1);
    cpu.write(addr, result);

    // SBC
    add(cpu, !result);
}
