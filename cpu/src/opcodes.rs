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
    BIT,
    BNE,

    UNK,
}

#[derive(Clone, Copy)]
pub struct Opcode {
    pub code: u8,
    pub mnemonic: Mnemonic,
    pub len: u8,
    pub cycles: u8,
    pub mode: AddressingMode,
}

impl Opcode {
    const fn new(code: u8, mnemonic: Mnemonic, len: u8, cycles: u8, mode: AddressingMode) -> Self {
        Opcode {
            code,
            mnemonic,
            len,
            cycles,
            mode,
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
        }
    }
}

// We build a static array of exactly 256 elements.
// This allows O(1) instant lookup: let op = OPCODES_LIST[opcode_byte as usize];
pub static OPCODES_LIST: [Opcode; 256] = create_opcode_table();

const fn create_opcode_table() -> [Opcode; 256] {
    let mut table = [Opcode::empty(0); 256];

    // --- LDA ---
    table[0xA9] = Opcode::new(0xA9, Mnemonic::LDA, 2, 2, AddressingMode::Immediate);
    table[0xA5] = Opcode::new(0xA5, Mnemonic::LDA, 2, 3, AddressingMode::ZeroPage);
    table[0xB5] = Opcode::new(0xB5, Mnemonic::LDA, 2, 4, AddressingMode::ZeroPageX);
    table[0xAD] = Opcode::new(0xAD, Mnemonic::LDA, 3, 4, AddressingMode::Absolute);
    table[0xBD] = Opcode::new(0xBD, Mnemonic::LDA, 3, 4, AddressingMode::AbsoluteX);
    table[0xB9] = Opcode::new(0xB9, Mnemonic::LDA, 3, 4, AddressingMode::AbsoluteY);
    table[0xA1] = Opcode::new(0xA1, Mnemonic::LDA, 2, 6, AddressingMode::IndirectX);
    table[0xB1] = Opcode::new(0xB1, Mnemonic::LDA, 2, 5, AddressingMode::IndirectY);

    // --- TAX ---
    table[0xAA] = Opcode::new(0xAA, Mnemonic::TAX, 1, 2, AddressingMode::Implied);

    // --- BRK (Force Interrupt) ---
    table[0x00] = Opcode::new(0x00, Mnemonic::BRK, 1, 7, AddressingMode::Implied);

    table
}
