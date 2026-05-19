#[derive(Default)]
pub struct ProgramCounter {
    counter: u16,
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
