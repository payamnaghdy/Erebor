use crate::cpu::CPU;
use crate::flags::StatusFlags;
use crate::instructions::Execute;

pub struct ADC;

impl Execute for ADC {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M) {
        let addr = address.expect("ADC requires an address");
        let value = memory.cpu_read(addr);

        let a_before = cpu.register_a;

        //todo handle overflow
        let (result, _) = a_before.overflowing_add(value);

        cpu.register_a = result;
        cpu.update_nz_flags(cpu.register_a);
    }
}
