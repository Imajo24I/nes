use crate::system::cpu::Cpu;
use anyhow::Result;
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::from_reader;
use std::cell::RefCell;
use std::fs::File;
use std::io::BufReader;
use std::panic::catch_unwind;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

pub struct Bus {
    pub ram: [u8; 65536],
}

impl Bus {
    fn default() -> Self {
        Self { ram: [0; 65536] }
    }

    pub fn new(_: &Path) -> Result<Self> {
        Ok(Self::default())
    }

    pub fn cpu_read(&self, addr: u16) -> u8 {
        self.ram[addr as usize]
    }

    pub fn cpu_write(&mut self, addr: u16, data: u8) {
        self.ram[addr as usize] = data;
    }
}

#[derive(Debug, Deserialize)]
struct Test {
    #[serde(rename = "initial")]
    initial_state: State,
    #[serde(rename = "final")]
    final_state: State,
    cycles: Vec<(u16, u8, String)>,
}

#[derive(Debug, Deserialize)]
struct State {
    pub pc: u16,
    pub s: u8,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub p: u8,
    pub ram: Vec<(u16, u8)>,
}

/// Uses https://github.com/SingleStepTests/65x02/tree/main/nes6502
/// to test every instruction individually 10.000 times
///
/// To run, create a folder named `test_data` in the root of this project
/// and download and move every file from https://github.com/SingleStepTests/65x02/tree/main/nes6502/v1 to this folder.
/// Then run `cargo test`. Note that `cargo test --release` will not catch overflow and underflow bugs
///
/// Run with `-- --nocapture` to see logging information
#[test]
pub fn test_instructions() {
    let total = Instant::now();

    (0..=u8::MAX).into_par_iter().for_each(|instruction| {
        for test in load_instruction_tests(instruction) {
            let mut cpu = Cpu::new(Rc::new(RefCell::new(Bus::default())));

            // Prepare CPU State
            let state = &test.initial_state;
            cpu.pc = state.pc;
            cpu.a_reg = state.a;
            cpu.x_reg = state.x;
            cpu.y_reg = state.y;
            cpu.s_reg = state.s;
            cpu.status = state.p;

            for (addr, value) in &state.ram {
                cpu.write(*addr, *value);
            }

            // Run instruction
            cpu.tick();

            // Compare States
            let state = test.final_state;

            // Extract CPU state before catch_unwind to avoid UnsafeCell issues
            let cpu_pc = cpu.pc;
            let cpu_a = cpu.a_reg;
            let cpu_x = cpu.x_reg;
            let cpu_y = cpu.y_reg;
            let cpu_s = cpu.s_reg;
            let cpu_status = cpu.status;
            let cpu_cycles = cpu.cycles;

            let mut actual_ram = std::collections::HashMap::new();
            for (addr, _) in &state.ram {
                actual_ram.insert(*addr, cpu.read(*addr));
            }

            // Assert correct state
            if let Err(err) = catch_unwind(|| {
                assert_eq!(cpu_pc, state.pc);
                assert_eq!(cpu_a, state.a);
                assert_eq!(cpu_x, state.x);
                assert_eq!(cpu_y, state.y);
                assert_eq!(cpu_s, state.s);
                assert_eq!(cpu_status, state.p);
                assert_eq!((cpu_cycles + 1) as usize, test.cycles.len());

                for (addr, value) in state.ram.clone() {
                    assert_eq!(actual_ram[&addr], value);
                }
            }) {
                // Print out relevant states for debugging purposes
                let mut emulator_ram = Vec::new();
                for (addr, _) in &state.ram {
                    emulator_ram.push((addr, cpu.read(*addr)));
                }

                println!(
                    "\nEmulator State - pc: {:?}, a: {:?}, x: {:?}, y: {:?}, s: {:?}, p: {:?}, cycles: {:?}",
                    cpu.pc,
                    cpu.a_reg,
                    cpu.x_reg,
                    cpu.y_reg,
                    cpu.s_reg,
                    cpu.status,
                    cpu.cycles + 1
                );
                println!("Emulator Memory: {:?}\n", emulator_ram);

                println!(
                    "Initial Test State - pc: {:?}, a: {:?}, x: {:?}, y: {:?}, s: {:?}, p: {:?}",
                    test.initial_state.pc,
                    test.initial_state.a,
                    test.initial_state.x,
                    test.initial_state.y,
                    test.initial_state.s,
                    test.initial_state.p
                );
                println!("Initial Test Memory: {:?}", test.initial_state.ram);
                println!("Test Cycles: {:?}\n", test.cycles);

                println!(
                    "Final Test State - pc: {:?}, a: {:?}, x: {:?}, y: {:?}, s: {:?}, p: {:?}",
                    state.pc, state.a, state.x, state.y, state.s, state.p
                );
                println!("Final Test Memory: {:?}", state.ram);

                panic!("{:?}", err);
            }
        }
    });

    println!(
        "Total time for all cpu tests: {:?} seconds\n",
        total.elapsed().as_secs_f32()
    );
}

fn load_instruction_tests(instruction: u8) -> Vec<Test> {
    let path = std::env::current_dir()
        .unwrap()
        .join("../../../test_data")
        .join(format!("{:02x}.json", instruction));

    let file = File::open(&path).expect(&format!(
        "Failed to retrieve test data for instruction {:#02x} under {:?}",
        instruction, &path
    ));

    let reader = BufReader::new(file);
    from_reader(reader).expect("Failed to parse test file")
}
