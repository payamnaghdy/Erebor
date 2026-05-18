pub mod opcodes;
use opcodes::{AddressingMode, OPCODES_LIST};
const CARRY_FLAG: u8 = 0b0000_0001;
const ZERO_FLAG: u8 = 0b0000_0010;
const INTERRUPT_FLAG: u8 = 0b0000_0100;
const DECIMAL_FLAG: u8 = 0b0000_1000;
const BREAK_FLAG: u8 = 0b0001_0000;
const UNUSED_FLAG: u8 = 0b0010_0100;
const OVERFLOW_FLAG: u8 = 0b0100_0000;
const NEGATIVE_FLAG: u8 = 0b1000_0000;

pub trait CpuMemory {
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, data: u8);
}

pub struct CPU {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub status: u8,
    pub program_counter: u16,
    pub stack_pointer: u8,
    pub cycles: u64, // Total master CPU cycles consumed
}
impl Default for CPU {
    fn default() -> Self {
        CPU {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: 0b0010_0100, // Default flags set (Interrupt disable default)
            program_counter: 0,
            stack_pointer: 0xFD,
            cycles: 0,
        }
    }
}
impl CPU {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn step<M: CpuMemory>(&mut self, memory: &mut M) {
        let raw_opcode = memory.cpu_read(self.program_counter);

        // Phase 1: Instant O(1) table lookup
        let opcode = OPCODES_LIST[raw_opcode as usize];

        // Advance PC past the opcode byte itself
        self.program_counter += 1;
        let pc_state_before_execution = self.program_counter;

        // Phase 2: Compute the memory address where the operand lives
        let target_address = self.get_operand_address(&opcode.mode, memory);

        // Phase 3: Route directly to instruction behaviors by mnemonic name string
        match opcode.mnemonic {
            "LDA" => {
                let addr = target_address.expect("LDA requires a valid target memory address");
                let value = memory.cpu_read(addr);
                self.register_a = value;
                self.update_nz_flags(self.register_a);
            }
            "TAX" => {
                self.register_x = self.register_a;
                self.update_nz_flags(self.register_x);
            }
            "BRK" => {
                // Break / system interrupt handling logic
                return;
            }
            _ => panic!(
                "Instruction '{}' ({:#X}) not implemented yet.",
                opcode.mnemonic, raw_opcode
            ),
        }

        // Account for how many memory bytes this instruction naturally occupies
        // We adjust based on bytes fetched during address generation phase
        let bytes_consumed = (opcode.len - 1) as u16;
        self.program_counter = pc_state_before_execution + bytes_consumed;

        // Add the standard hardware cycles spent to our master clock pool
        self.cycles += opcode.cycles as u64;
    }

    /// Translates an Addressing Mode into a physical 16-bit memory location.
    /// Returns `None` for Implied or Accumulator modes which don't read system memory.
    fn get_operand_address<M: CpuMemory>(&self, mode: &AddressingMode, memory: &M) -> Option<u16> {
        match mode {
            AddressingMode::Immediate => Some(self.program_counter),

            AddressingMode::ZeroPage => Some(memory.cpu_read(self.program_counter) as u16),

            AddressingMode::Absolute => {
                let lo = memory.cpu_read(self.program_counter) as u16;
                let hi = memory.cpu_read(self.program_counter + 1) as u16;
                Some((hi << 8) | lo)
            }

            AddressingMode::ZeroPageX => {
                let base = memory.cpu_read(self.program_counter);
                let addr = base.wrapping_add(self.register_x) as u16; // 6502 zero-page wraps securely
                Some(addr)
            }

            AddressingMode::Implied => None,

            _ => todo!("Implement remaining address modes: {:?}", mode),
        }
    }
    fn set_flag(&mut self, flag: u8) {
        self.status |= flag;
    }

    fn clear_flag(&mut self, flag: u8) {
        self.status |= !flag;
    }
    fn is_flag_set(&self, flag: u8) -> bool {
        (self.status & flag) != 0
    }
    fn update_nz_flags(&mut self, value: u8) {
        if value == 0 {
            self.set_flag(ZERO_FLAG);
        } else {
            self.clear_flag(ZERO_FLAG);
        }
        if (value & 0b1000_0000) != 0 {
            self.set_flag(NEGATIVE_FLAG);
        } else {
            self.clear_flag(NEGATIVE_FLAG);
        }
    }
}
