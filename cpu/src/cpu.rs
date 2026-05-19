use crate::flags::StatusFlags;
use crate::opcodes::{AddressingMode, Mnemonic, OPCODES_LIST};
use crate::program_counter::ProgramCounter;

pub trait CpuMemory {
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, data: u8);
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

    pub fn set_progtam_counter(&mut self, value: u16) {
        self.program_counter.set_counter(value);
    }
    pub fn step<M: CpuMemory>(&mut self, memory: &mut M) {
        let raw_opcode = memory.cpu_read(self.program_counter.get_counter());

        let opcode = OPCODES_LIST[raw_opcode as usize];

        self.program_counter.step();

        let target_address = self.get_operand_address(&opcode.mode, memory);
        let runner_fn: fn(&mut Self, Option<u16>, &mut M) =
            unsafe { std::mem::transmute(opcode.run) };
        runner_fn(self, target_address, memory);

        // Account for how many memory bytes this instruction naturally occupies
        // We adjust based on bytes fetched during address generation phase
        let bytes_consumed = (opcode.len - 1) as u16;
        self.program_counter.add_bytes_consumed(bytes_consumed);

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
            AddressingMode::Relative => {
                let offset = memory.cpu_read(self.program_counter.get_counter()) as i8;

                let next_pc = self.program_counter.get_counter() + 1;

                // 3. Do the signed addition: next_pc + offset
                // We cast to i32 safely to handle jumps that cross boundaries, then back to u16
                let target_address = (next_pc as i32 + offset as i32) as u16;

                Some(target_address)
            }
            _ => todo!("Implement remaining address modes: {:?}", mode),
        }
    }
}
