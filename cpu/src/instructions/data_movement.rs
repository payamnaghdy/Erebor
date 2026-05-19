use crate::cpu::CPU;
use crate::flags::StatusFlags;
use crate::instructions::Execute;

pub struct LDA;

impl Execute for LDA {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M) {
        let addr = address.expect("LDA requiers an address");
        let value = memory.cpu_read(addr);
        cpu.register_a = value;
        cpu.update_nz_flags(cpu.register_a);
    }
}

pub struct TAX;

impl Execute for TAX {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M) {
        cpu.register_x = cpu.register_a;
        cpu.update_nz_flags(cpu.register_x);
    }
}
