use crate::core::mmu;
mod flags;
mod mode;
mod oam_entry;
mod test;

struct PPU {
    mode: mode::PpuMode,
    ly: u8,
    pub scanline: i32,
    cycles: u32,
    dot: u32,
}

impl PPU {
    pub fn new() -> Self {
        PPU {
            mode: mode::PpuMode::HBlank,
            ly: 0,
            scanline: 0,
            cycles: 0,
            dot: 0,
        }
    }
    // 1 dot = 1 T-cycles
    fn step_dot(&mut self, mmu: &mut mmu::Mmu) {
        if (mmu.lcdc_read() & (1 << 7) == 0) {
            self.dot = 0;
            self.ly = 0;
            self.mode = mode::PpuMode::HBlank;
            mmu.ly_write(self.ly);
            return;
        }
        mmu.ly_write(self.ly);
        if self.ly >= 144 {
            self.mode = mode::PpuMode::VBlank;
        } else {
            if self.dot < 80 {
                self.mode = mode::PpuMode::OamScan;
            } else if self.dot < 252 {
                self.mode = mode::PpuMode::PixelTransfer;
            } else {
                self.mode = mode::PpuMode::HBlank;
            }
        }
        self.dot += 1;
        if self.dot >= 456 {
            self.dot = 0;
            self.ly += 1;
            if self.ly >= 154 {
                self.ly = 0;
            }
        }
    }
}
