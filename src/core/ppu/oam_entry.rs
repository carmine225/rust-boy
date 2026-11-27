use crate::core::ppu::flags;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OamEntry {
    y: u8,
    x: u8,
    tile: u8,
    flags: flags::Flags,
}
impl OamEntry {
    pub fn read(oam_raw: &[u8], index_obj: usize) -> Self {
        let base = index_obj * 4;
        OamEntry {
            y: oam_raw[base],
            x: oam_raw[base + 1],
            tile: oam_raw[base + 2],
            flags: flags::Flags(oam_raw[base + 3]),
        }
    }
}

/*
Bit7   BG and Window over OBJ (0=No, 1=BG and Window colors 1-3 over the OBJ)
Bit6   Y flip                (0=Normal, 1=Vertically mirrored)
Bit5   X flip                (0=Normal, 1=Horizontally mirrored)
Bit4   Palette number        **Non CGB Mode Only** (0=OBP0, 1=OBP1)
Bit3   Tile VRAM-Bank        **CGB Mode Only**     (0=Bank 0, 1=Bank 1)
Bit2-0 Palette number        **CGB Mode Only**     (OBP0-7)
*/
