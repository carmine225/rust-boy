#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags(pub u8);

impl Flags {
    pub fn bg_over_obj(self) -> bool {
        (self.0 & (1 << 7)) != 0
    }
    pub fn y_flip(self) -> bool {
        (self.0 & (1 << 6)) != 0
    }
    pub fn x_flip(self) -> bool {
        (self.0 & (1 << 5)) != 0
    }
    pub fn dmg_palette(self) -> bool {
        (self.0 & (1 << 4)) != 0
    }
    pub fn cgb_vram_bank(self) -> u8 {
        (self.0 >> 3) & 0b0000_0001
    }
    pub fn cgb_palette(self) -> u8 {
        self.0 & 0b0000_0111
    }
}
