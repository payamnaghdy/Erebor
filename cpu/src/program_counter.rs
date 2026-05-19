use std::num::Wrapping;

#[derive(Default)]
pub struct ProgramCounter {
    counter: Wrapping<u16>,
}

impl ProgramCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_counter(&mut self, new_counter: u16) {
        self.counter = Wrapping(new_counter);
    }

    pub fn get_counter(&self) -> u16 {
        self.counter.0
    }

    pub fn step(&mut self) {
        self.counter += Wrapping(1);
    }
    pub fn add_bytes_consumed(&mut self, bytes: u16) {
        self.counter += Wrapping(bytes);
    }

    pub fn reset(&mut self) {
        self.set_counter(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inital_value() {
        let pc = ProgramCounter::new();
        assert_eq!(pc.get_counter(), 0)
    }

    #[test]
    fn test_reset() {
        let mut pc = ProgramCounter::new();
        pc.set_counter(0xFF00);
        assert_eq!(pc.get_counter(), 0xFF00);
        pc.reset();
        assert_eq!(pc.get_counter(), 0);
    }

    #[test]
    fn test_step() {
        let mut pc = ProgramCounter::new();
        pc.step();
        assert_eq!(pc.get_counter(), 0x0001);
        pc.set_counter(0xFFFF);
        pc.step();
        assert_eq!(pc.get_counter(), 0);
    }

    #[test]
    fn test_add_bytes() {
        let mut pc = ProgramCounter::new();
        pc.add_bytes_consumed(0x3210);
        assert_eq!(pc.get_counter(), 0x3210);
        pc.add_bytes_consumed(0xCDF0);
        assert_eq!(pc.get_counter(), 0);
    }
}
