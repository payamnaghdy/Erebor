pub mod opcodes;
use std::u16;

use opcodes::{AddressingMode, Mnemonic, OPCODES_LIST};

trait StatusFlags {
    const CARRY: u8 = 0b0000_0001;
    const ZERO: u8 = 0b0000_0010;
    const INTERRUPT: u8 = 0b0000_0100;
    const DECIMAL: u8 = 0b0000_1000;
    const BREAK: u8 = 0b0001_0000;
    const UNUSED: u8 = 0b0010_0100;
    const OVERFLOW: u8 = 0b0100_0000;
    const NEGATIVE: u8 = 0b1000_0000;

    fn get_status(&self) -> u8;
    fn set_status(&mut self, status: u8);

    fn set_flag(&mut self, flag: u8) {
        let current = self.get_status();
        self.set_status(current | flag);
    }

    fn clear_flag(&mut self, flag: u8) {
        let current = self.get_status();
        self.set_status(current & !flag);
    }

    fn is_flag_set(&self, flag: u8) -> bool {
        (self.get_status() & flag) != 0
    }

    fn update_nz_flags(&mut self, value: u8) {
        if value == 0 {
            self.set_flag(Self::ZERO);
        } else {
            self.clear_flag(Self::ZERO);
        }

        if (value & Self::NEGATIVE) != 0 {
            self.set_flag(Self::NEGATIVE);
        } else {
            self.clear_flag(Self::NEGATIVE);
        }
    }
}

pub trait CpuMemory {
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, data: u8);
}
struct ProgramCounter {
    counter: u16,
}
impl Default for ProgramCounter {
    fn default() -> Self {
        ProgramCounter { counter: 0 }
    }
}
impl ProgramCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_counter(&mut self, new_counter: u16) {
        self.counter = new_counter;
    }

    pub fn get_counter(&self) -> u16 {
        self.counter
    }

    pub fn step(&mut self) {
        self.counter += 1;
    }
    pub fn add_bytes_consumed(&mut self, bytes: u16) {
        self.counter += bytes;
    }

    pub fn reset(&mut self) {
        self.set_counter(0);
    }
}

pub struct CPU {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub status: u8,
    program_counter: ProgramCounter,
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
            program_counter: ProgramCounter::new(),
            stack_pointer: 0xFD,
            cycles: 0,
        }
    }
}
impl StatusFlags for CPU {
    fn get_status(&self) -> u8 {
        self.status
    }
    fn set_status(&mut self, status: u8) {
        self.status = status;
    }
}
impl CPU {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn reset_progtam_counter(&mut self) {
        self.program_counter.reset();
    }
    pub fn step<M: CpuMemory>(&mut self, memory: &mut M) {
        let raw_opcode = memory.cpu_read(self.program_counter.get_counter());

        // Phase 1: Instant O(1) table lookup
        let opcode = OPCODES_LIST[raw_opcode as usize];

        // Advance PC past the opcode byte itself
        self.program_counter.step();

        // Phase 2: Compute the memory address where the operand lives
        let target_address = self.get_operand_address(&opcode.mode, memory);

        // Phase 3: Route directly to instruction behaviors by mnemonic name string
        match opcode.mnemonic {
            Mnemonic::LDA => {
                let addr = target_address.expect("LDA requires a valid target memory address");
                let value = memory.cpu_read(addr);
                self.register_a = value;
                self.update_nz_flags(self.register_a);
            }
            Mnemonic::TAX => {
                self.register_x = self.register_a;
                self.update_nz_flags(self.register_x);
            }
            Mnemonic::BRK => {
                // Break / system interrupt handling logic
                return;
            }
            _ => panic!("Instruction not implemented yet.",),
        }

        // Account for how many memory bytes this instruction naturally occupies
        // We adjust based on bytes fetched during address generation phase
        let bytes_consumed = (opcode.len - 1) as u16;
        self.program_counter.add_bytes_consumed(bytes_consumed);
        // Add the standard hardware cycles spent to our master clock pool
        self.cycles += opcode.cycles as u64;
    }

    /// Translates an Addressing Mode into a physical 16-bit memory location.
    /// Returns `None` for Implied or Accumulator modes which don't read system memory.
    fn get_operand_address<M: CpuMemory>(&self, mode: &AddressingMode, memory: &M) -> Option<u16> {
        match mode {
            AddressingMode::Immediate => Some(self.program_counter.get_counter()),

            AddressingMode::ZeroPage => {
                Some(memory.cpu_read(self.program_counter.get_counter()) as u16)
            }

            AddressingMode::Absolute => {
                let lo = memory.cpu_read(self.program_counter.get_counter()) as u16;
                let hi = memory.cpu_read(self.program_counter.get_counter() + 1) as u16;
                Some((hi << 8) | lo)
            }

            AddressingMode::ZeroPageX => {
                let base = memory.cpu_read(self.program_counter.get_counter());
                let addr = base.wrapping_add(self.register_x) as u16; // 6502 zero-page wraps securely
                Some(addr)
            }

            AddressingMode::Implied => None,

            _ => todo!("Implement remaining address modes: {:?}", mode),
        }
    }
}
