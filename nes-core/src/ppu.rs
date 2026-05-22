use crate::cartridge::Cartridge;
use std::cell::RefCell;
use std::rc::Rc;

const COLORS: [(u8, u8, u8); 0x40] = [
    (84,84,84),(0,30,116),(8,16,144),
    (48,0,136),(68,0,100),(92,0,48),
    (84,4,0),(60,24,0),(32,42,0),
    (8,58,0),(0,64,0),(0,60,0),
    (0,50,60),(0,0,0),(0,0,0),(0,0,0),
    (152,150,152),(8,76,196),(48,50,236),
    (92,30,228),(136,20,176),(160,20,100),
    (152,34,32),(120,60,0),(84,90,0),
    (40,114,0),(8,124,0),(0,118,40),
    (0,102,120),(0,0,0),(0,0,0),(0,0,0),
    (236,238,236),(76,154,236),(120,124,236),
    (176,98,236),(228,84,236),(236,88,180),
    (236,106,100),(212,136,32),(160,170,0),
    (116,196,0),(76,208,32),(56,204,108),
    (56,180,204),(60,60,60),(0,0,0),(0,0,0),
    (236,238,236),(168,204,236),(188,188,236),
    (212,178,236),(236,174,236),(236,174,212),
    (236,180,176),(228,196,144),(204,210,120),
    (180,222,120),(168,226,144),(152,226,180),
    (160,214,228),(160,162,160),(0,0,0),(0,0,0),
];

const PATTERN_TABLE_SIZE: u16 = 0x1000;
const NAME_TABLE_START: u16 = 0x2000;
const PALETTE_START: u16 = 0x3F00;

pub struct Ppu {
    cartridge: Rc<RefCell<Cartridge>>,

    name_table: [[u8; 1024]; 2],
    palette_table: [u8; 32],
    pattern_table: [[u8; 4096]; 2],
    pattern_table_sprite: [Sprite; 2]
}

impl Ppu {
    pub fn new(cartridge: Rc<RefCell<Cartridge>>) -> Self {
        Self {
            cartridge,
            name_table: [[0; 1024]; 2],
            palette_table: [0; 32],
            pattern_table: [[0; 4096]; 2],
            pattern_table_sprite: [Sprite::new(); 2]
        }
    }

    pub fn ppu_read(&self, addr: u16) -> u8 {
        if addr <= 0x1FFF {
            self.pattern_table[((addr & 0x1000) >> 12) as usize][(addr & 0x0FFF) as usize]
        } else if addr <= 0x3EFF {
            0
        } else if addr <= 0x3FFF {
            let mut offset = addr & 0x001F;
            if offset == 0x0010 { offset = 0x0000; }
            else if offset == 0x0014 { offset = 0x0004; }
            else if offset == 0x0018 { offset = 0x0008; }
            else if offset == 0x001C { offset = 0x000C; }
            self.palette_table[offset as usize]
        } else {
            self.cartridge.borrow().ppu_read(addr)
        }
    }

    pub fn ppu_write(&mut self, addr: u16, data: u8) {
        if addr <= 0x1FFF {
            self.pattern_table[((addr & 0x1000) >> 12) as usize][(addr & 0x0FFF) as usize] = data;
        } else if addr <= 0x3EFF {
        } else if addr <= 0x3FFF {
            let mut offset = addr & 0x001F;
            if offset == 0x0010 { offset = 0x0000; }
            else if offset == 0x0014 { offset = 0x0004; }
            else if offset == 0x0018 { offset = 0x0008; }
            else if offset == 0x001C { offset = 0x000C; }
            self.palette_table[offset as usize] = data;
        } else {
            self.cartridge.borrow_mut().ppu_write(addr, data);
        }
    }
    
    pub fn cpu_read(&self, addr: u16) -> u8 {
        let addr = addr & 0x0007;
        0
    }

    pub fn cpu_write(&mut self, addr: u16, data: u8) {
        let addr = addr & 0x0007;
    }

    pub fn get_pattern_table(&mut self, table_nr: u8, palette: u8) -> &Sprite {
        // Iterate through the 16x16 tiles pattern table
        for table_y in 0..16 {
            for table_x in 0..16 {
                // Each tile is 16 bytes
                let offset = table_y * 256 + table_x * 16;

                // Iterate through all 8 rows of 8 pixels
                for tile_row in 0..8 {
                    // Most and Least significant bits of the pixel index
                    let mut tile_least = self.ppu_read(table_nr as u16 * PATTERN_TABLE_SIZE + offset + tile_row);
                    let mut tile_most = self.ppu_read(table_nr as u16 * PATTERN_TABLE_SIZE + offset + tile_row + 8);

                    for tile_col in 0..8 {
                        let pixel_index = (tile_least & 1) + (tile_most & 1);
                        tile_least = tile_least >> 1;
                        tile_most = tile_most >> 1;

                        let color = self.color_from_palette(palette, pixel_index);
                        self.pattern_table_sprite[table_nr as usize].set_pixel(
                            (table_x * 8 + (7 - tile_col)) as u8,
                            (table_y * 8 + tile_row) as u8,
                            color
                        );
                    }
                }
            }
        }

        &self.pattern_table_sprite[table_nr as usize]
    }

    pub fn color_from_palette(&mut self, palette: u8, pixel: u8) -> Pixel {
        Pixel { color: COLORS[self.ppu_read(PALETTE_START + ((palette as u16) << 2) + pixel as u16) as usize] }
    }
}

#[derive(Default, Copy, Clone)]
pub struct Pixel {
    color: (u8, u8, u8)
}

impl Pixel {
    pub fn new(r: u8, b: u8, g: u8) -> Self {
        Self { color: (r, b, g) }
    }
}

#[derive(Copy, Clone)]
pub struct Sprite {
    contents: [[Pixel; 128]; 128]
}

impl Sprite {
    pub fn new() -> Self {
        Self { contents: [[Pixel::default(); 128]; 128] }
    }

    pub fn get_pixel(&self, x: u8, y: u8) -> Pixel {
        self.contents[x as usize][y as usize]
    }

    pub fn set_pixel(&mut self, x: u8, y: u8, pixel: Pixel) {
        self.contents[x as usize][y as usize] = pixel;
    }
}
