use mos6502_cpu::cpu::CpuMemory;
use ricoh2c02_ppu::PpuMemory;

pub struct Bus {
    pub cpu_ram: [u8; 2048],
    pub ppu_vram: [u8; 2048],
    // The CPU communicates with the PPU chip via these 8 registers mapped to 0x2000
    pub ppu_registers: [u8; 8],
}
impl Default for Bus {
    fn default() -> Self {
        Bus {
            cpu_ram: [0; 2048],
            ppu_vram: [0; 2048],
            ppu_registers: [0; 8],
        }
    }
}
impl Bus {
    pub fn new() -> Self {
        Self::default()
    }
}

// 1. Implement Memory routing for the CPU Chip
impl CpuMemory for Bus {
    fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            // 1. Internal Work RAM (2KB mirrored up to $1FFF)
            0x0000..=0x1FFF => self.cpu_ram[(addr & 0x07FF) as usize],

            // 2. PPU Registers (8 registers mirrored up to $3FFF)
            0x2000..=0x3FFF => self.ppu_registers[(addr & 0x0007) as usize],

            // 3. Audio & Controllers I/O
            0x4000..=0x4017 => {
                // TODO: Read from APU registers or Controller ports
                0
            }

            // 4. Cartridge Save/Work RAM (If present in cartridge)
            0x6000..=0x7FFF => {
                // TODO: Read from cartridge internal RAM
                0
            }

            // 5. Cartridge Program Code (PRG-ROM)
            0x8000..=0xFFFF => {
                // This points straight to the game code on the cartridge!
                //TODO self.read_prg_rom(addr)
                0
            }

            // Everything else ($4018 to $5FFF) defaults to unmapped/open bus
            _ => 0,
        }
    }

    fn cpu_write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x1FFF => self.cpu_ram[(addr & 0x07FF) as usize] = data,
            0x2000..=0x3FFF => self.ppu_registers[(addr & 0x0007) as usize] = data,
            _ => {}
        }
    }
}

// 2. Implement Video Memory routing for the PPU Chip
impl PpuMemory for Bus {
    fn ppu_read(&self, addr: u16) -> u8 {
        match addr {
            0x2000..=0x3FFF => self.ppu_vram[(addr & 0x07FF) as usize], // Nametable VRAM
            _ => 0,
        }
    }

    fn ppu_write(&mut self, addr: u16, data: u8) {
        match addr {
            0x2000..=0x3FFF => self.ppu_vram[(addr & 0x07FF) as usize] = data,
            _ => {}
        }
    }
}
