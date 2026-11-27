use crate::core::mmu::Mmu;

impl Mmu {
    pub fn oam_read(&mut self, address: u16) -> u8 {
        self.oam[(address - 0xFE00) as usize]
    }
    pub fn vram_read(&mut self, address: u16) -> u8 {
        self.vram[(address - 0x8000) as usize]
    }
    pub fn lcdc_read(&mut self) -> u8 {
        self.io_registers[0x40]
    }
    pub fn ly_read(&self) -> u8 {
        self.io_registers[0x44]
    }
    pub fn ly_write(&mut self, value: u8) {
        self.io_registers[0x44] = value;
    }
}
