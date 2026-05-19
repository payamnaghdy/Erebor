mod bus;

use bus::Bus;
use mos6502_cpu::CPU;
use ricoh2c02_ppu::PPU;

fn main() {
    let mut bus = Bus::new();
    let mut cpu = CPU::new();
    let mut ppu = PPU::new();

    // Prepare a basic test instruction on the motherboard
    use mos6502_cpu::cpu::CpuMemory;
    cpu.reset_progtam_counter();
    bus.cpu_write(0x0000, 0xA9); // LDA Immediate
    bus.cpu_write(0x0001, 0xFF); // Load 0xFF into Acc

    println!("Starting full hardware simulation loop...");

    // Emulation Master Loop
    for _ in 0..5 {
        // 1. Tick the CPU by one instruction
        cpu.step(&mut bus);
        println!("CPU Ticked. Accumulator = {:#X}", cpu.register_a);

        // 2. The PPU clock runs 3 times faster than the CPU.
        // Assuming our step took roughly 2 CPU cycles, we sync the PPU up:
        let cpu_cycles_spent = 2;
        for _ in 0..(cpu_cycles_spent * 3) {
            let _frame_ready = ppu.step(&mut bus);
            // If frame_ready is true, you would pass your PPU pixel framebuffer
            // over to the pixels/winit window engine!
        }
        println!(
            "PPU Synced. Current Scanline: {}, Cycle: {}",
            ppu.scanline, ppu.cycle
        );
    }
}
