// In cpu/src/dispatch.rs
use crate::cpu::CpuMemory;
use crate::opcodes::Mnemonic;
use crate::CPU;

macro_rules! execute_mnemonic {
    ($cpu:expr, $addr:expr, $mem:expr, $mnemonic:expr; {
        $($variant:ident => $path:ty),* $(,)?
    }) => {
        match $mnemonic {
            $(
                Mnemonic::$variant => <$path as crate::instructions::Execute>::run($cpu, $addr, $mem),
            )*
            Mnemonic::UNK => panic!("Unknown instruction context"),
        }
    };
}

// Expose a single, clean function for the CPU to call
pub fn dispatch<M: CpuMemory>(
    cpu: &mut CPU,
    mnemonic: Mnemonic,
    address: Option<u16>,
    memory: &mut M,
) {
    execute_mnemonic!(cpu, address, memory, mnemonic; {
        LDA => crate::instructions::data_movement::LDA,
        TAX => crate::instructions::data_movement::TAX,
        BIT => crate::instructions::bit::BIT,
        BNE => crate::instructions::branching::BNE,
        BRK => crate::instructions::system::BRK,
        // This is your master central checklist! Add new instructions here.
    });
}
