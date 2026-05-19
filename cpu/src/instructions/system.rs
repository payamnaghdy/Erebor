use crate::cpu::CPU;
use crate::instructions::Execute;

pub struct BRK;

impl Execute for BRK {
    fn run<M: crate::cpu::CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M) {
        // todo implement after implementing stack
    }
}
