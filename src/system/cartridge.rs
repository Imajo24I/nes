use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use crate::system::mapper::{Mapper, NRom};

const HEADER_SIZE: usize = 16;
const TRAINER_SIZE: i64 = 512;
const PRG_ROM_BANK_SIZE: usize = 16384;
const CHR_ROM_BANK_SIZE: usize = 8192;

pub struct Cartridge {
    prg_rom: Vec<u8>,
    chr_rom: Vec<u8>,
    mapper: Box<dyn Mapper>,

    mapper_id: u8,
    prg_banks: u8,
    chr_banks: u8,
}

impl Cartridge {
    pub fn from_filepath(path: &Path) -> Result<Self, std::io::Error> {
        let mut reader = BufReader::new(File::open(path)?);

        let mut header_bytes = [0; HEADER_SIZE];
        reader.read(&mut header_bytes).expect("Failed to read header");
        let header = CartridgeHeader::from_bytes(header_bytes);

        let trainer_present = (header.mapper_high & 0b100) == 1;
        if trainer_present {
            reader.seek_relative(TRAINER_SIZE)?;
        }

        let mut prg_rom = vec![0; (header.prg_rom_chunks as usize) * PRG_ROM_BANK_SIZE];
        reader.read_exact(&mut prg_rom)?;

        let mut chr_rom = vec![0; (header.chr_rom_chunks as usize) * CHR_ROM_BANK_SIZE];
        reader.read_exact(&mut chr_rom)?;

        Ok(Self {
            prg_rom,
            chr_rom,
            mapper: Box::new(NRom::new(header.prg_rom_chunks, header.chr_rom_chunks)),

            mapper_id: ((header.mapper_high >> 4) << 4) | (header.mapper_low >> 4),
            prg_banks: header.prg_rom_chunks,
            chr_banks: header.chr_rom_chunks,
        })
    }

    pub fn cpu_read(&self, addr: u16) -> u8 {
        self.prg_rom[self.mapper.map_cpu_read(addr)]
    }

    pub fn cpu_write(&mut self, addr: u16, data: u8) {
        self.prg_rom[self.mapper.map_cpu_write(addr)] = data;
    }

    pub fn ppu_read(&self, addr: u16) -> u8 {
        self.chr_rom[self.mapper.map_ppu_read(addr)]
    }

    pub fn ppu_write(&mut self, addr: u16, data: u8) {
        self.chr_rom[self.mapper.map_ppu_write(addr)] = data;
    }
}

#[allow(unused)]
pub struct CartridgeHeader {
    name: [u8; 4],
    prg_rom_chunks: u8,
    chr_rom_chunks: u8,
    mapper_low: u8,
    mapper_high: u8,
    prg_ram_size: u8,
    tv_system1: u8,
    tv_system2: u8,
    unused: [u8; 5],
}

impl CartridgeHeader {
    fn from_bytes(data: [u8; 16]) -> Self {
        Self {
            name: data[0..=3].try_into().unwrap(),
            prg_rom_chunks: data[4],
            chr_rom_chunks: data[5],
            mapper_low: data[6],
            mapper_high: data[7],
            prg_ram_size: data[8],
            tv_system1: data[9],
            tv_system2: data[10],
            unused: data[11..=15].try_into().unwrap(),
        }
    }
}
