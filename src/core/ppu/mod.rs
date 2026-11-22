use crate::core::mmu;
mod flags;
mod oam_entry;
mod test;

struct PPU {
    pub scanline: i32,
    cycles: u32,
}

impl PPU {
    pub fn new() -> Self {
        PPU {
            scanline: 0,
            cycles: 0,
        }
    }
}
