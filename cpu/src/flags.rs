pub trait StatusFlags {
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
