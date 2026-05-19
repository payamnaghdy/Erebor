use crate::cpu::CpuMemory;
use crate::instructions::arithmetic_and_logic;
use crate::instructions::bit;
use crate::instructions::branching;
use crate::instructions::data_movement;
use crate::instructions::system;
use crate::instructions::Execute;
use crate::CPU;

//This added to prevent coupleing with the bus
//todo  change it to macros later
#[derive(Clone, Copy)]
pub struct FakeMemory;

impl CpuMemory for FakeMemory {
    fn cpu_read(&self, _: u16) -> u8 {
        0
    }
    fn cpu_write(&mut self, _: u16, _: u8) {}
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum AddressingMode {
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Indirect,
    IndirectX,
    IndirectY,
    Implied,
    Relative,
    Accumulator,
    None, // Used for invalid/unimplemented placeholder opcodes
}

#[derive(Clone, Copy)]
pub enum Mnemonic {
    LDA,
    TAX,
    BRK,

    UNK,
}

#[derive(Clone, Copy)]
pub struct Opcode<M: CpuMemory> {
    pub code: u8,
    pub mnemonic: Mnemonic,
    pub len: u8,
    pub cycles: u8,
    pub mode: AddressingMode,
    pub run: fn(&mut CPU, Option<u16>, &mut M),
}

impl<M: CpuMemory> Opcode<M> {
    const fn new(
        code: u8,
        mnemonic: Mnemonic,
        len: u8,
        cycles: u8,
        mode: AddressingMode,
        run: fn(&mut CPU, Option<u16>, &mut M),
    ) -> Self {
        Opcode {
            code,
            mnemonic,
            len,
            cycles,
            mode,
            run,
        }
    }

    // A blank placeholder for unmapped or unofficial bytes
    const fn empty(code: u8) -> Self {
        Opcode {
            code,
            mnemonic: Mnemonic::UNK,
            len: 1,
            cycles: 2,
            mode: AddressingMode::None,
            run: |_, _, _| panic!("Attempted to execute an unmapped instruction byte!"),
        }
    }
}

// We build a static array of exactly 256 elements.
// This allows O(1) instant lookup: let op = OPCODES_LIST[opcode_byte as usize];
pub static OPCODES_LIST: [Opcode<FakeMemory>; 256] = create_opcode_table();

const fn create_opcode_table() -> [Opcode<FakeMemory>; 256] {
    let mut table = [Opcode::empty(0); 256];

    // --- LDA ---
    table[0xA9] = Opcode::new(
        0xA9,
        Mnemonic::LDA,
        2,
        2,
        AddressingMode::Immediate,
        data_movement::LDA::run,
    );
    table[0xA5] = Opcode::new(
        0xA5,
        Mnemonic::LDA,
        2,
        3,
        AddressingMode::ZeroPage,
        data_movement::LDA::run,
    );
    table[0xB5] = Opcode::new(
        0xB5,
        Mnemonic::LDA,
        2,
        4,
        AddressingMode::ZeroPageX,
        data_movement::LDA::run,
    );
    table[0xAD] = Opcode::new(
        0xAD,
        Mnemonic::LDA,
        3,
        4,
        AddressingMode::Absolute,
        data_movement::LDA::run,
    );
    table[0xBD] = Opcode::new(
        0xBD,
        Mnemonic::LDA,
        3,
        4,
        AddressingMode::AbsoluteX,
        data_movement::LDA::run,
    );
    table[0xB9] = Opcode::new(
        0xB9,
        Mnemonic::LDA,
        3,
        4,
        AddressingMode::AbsoluteY,
        data_movement::LDA::run,
    );
    table[0xA1] = Opcode::new(
        0xA1,
        Mnemonic::LDA,
        2,
        6,
        AddressingMode::IndirectX,
        data_movement::LDA::run,
    );
    table[0xB1] = Opcode::new(
        0xB1,
        Mnemonic::LDA,
        2,
        5,
        AddressingMode::IndirectY,
        data_movement::LDA::run,
    );

    // --- TAX ---
    table[0xAA] = Opcode::new(
        0xAA,
        Mnemonic::TAX,
        1,
        2,
        AddressingMode::Implied,
        data_movement::TAX::run,
    );

    // --- BRK (Force Interrupt) ---
    table[0x00] = Opcode::new(
        0x00,
        Mnemonic::BRK,
        1,
        7,
        AddressingMode::Implied,
        system::BRK::run,
    );

    table
}
