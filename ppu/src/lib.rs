pub trait PpuMemory {
    fn ppu_read(&self, addr: u16) -> u8;
    fn ppu_write(&mut self, addr: u16, data: u8);
}

pub struct PPU {
    pub scanline: i16,
    pub cycle: i16,
    // OAM, Palettes, etc.
}

impl PPU {
    pub fn new() -> Self {
        PPU {
            scanline: 0,
            cycle: 0,
        }
    }

    // The motherboard calls this to tick the PPU forward by 1 dot/pixel clock
    pub fn step<M: PpuMemory>(&mut self, _bus: &mut M) -> bool {
        self.cycle += 1;
        if self.cycle >= 341 {
            self.cycle = 0;
            self.scanline += 1;
            if self.scanline >= 261 {
                self.scanline = -1;
                return true; // Frame complete signal (VBlank triggered)
            }
        }
        false
    }
}
