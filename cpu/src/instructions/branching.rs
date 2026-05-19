use crate::cpu::CPU;
use crate::flags::StatusFlags;
use crate::instructions::Execute;

pub struct BNE;

impl Execute for BNE {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, _: &mut M) {
        let target_pc = address.expect("BNE requires a relative target address");

        if !cpu.is_flag_set(CPU::ZERO) {
            cpu.set_progtam_counter(target_pc);
        }
    }
}
