use crate::cpu::{self, CPU};
use crate::flags::StatusFlags;
use crate::instructions::Execute;

pub struct BIT;

impl Execute for BIT {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M) {
        let addr = address.expect("BIT requires a target memory address");
        let value = memory.cpu_read(addr);

        if cpu.register_a & value == 0 {
            cpu.set_flag(CPU::ZERO);
        } else {
            cpu.clear_flag(CPU::ZERO);
        }

        if value & CPU::NEGATIVE != 0 {
            cpu.set_flag(CPU::NEGATIVE);
        } else {
            cpu.clear_flag(CPU::NEGATIVE);
        }

        if value & CPU::OVERFLOW != 0 {
            cpu.set_flag(CPU::OVERFLOW);
        } else {
            cpu.clear_flag(CPU::OVERFLOW);
        }
    }
}
