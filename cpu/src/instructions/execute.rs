use crate::cpu::{CpuMemory, CPU};

pub trait Execute {
    fn run<M: CpuMemory>(cpu: &mut CPU, address: Option<u16>, memory: &mut M);
}
