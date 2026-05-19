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

#[cfg(test)]
mod test {
    use super::*;

    #[derive(Default)]
    struct MockCpu {
        status: u8,
    }
    impl StatusFlags for MockCpu {
        fn get_status(&self) -> u8 {
            self.status
        }
        fn set_status(&mut self, status: u8) {
            self.status = status
        }
    }

    #[test]
    fn test_set_and_clear_flags() {
        let mut cpu = MockCpu::default();

        cpu.set_flag(MockCpu::CARRY);
        assert!(cpu.is_flag_set(MockCpu::CARRY));
        assert_eq!(cpu.get_status(), 0b0000_0001);

        cpu.set_flag(MockCpu::ZERO);
        assert!(cpu.is_flag_set(MockCpu::CARRY));
        assert!(cpu.is_flag_set(MockCpu::ZERO));
        assert_eq!(cpu.get_status(), 0b0000_0011);

        cpu.clear_flag(MockCpu::CARRY);
        assert!(!cpu.is_flag_set(MockCpu::CARRY));
        assert!(cpu.is_flag_set(MockCpu::ZERO));
    }

    #[test]
    fn test_update_nz_flags_zero() {
        let mut cpu = MockCpu::default();
        cpu.update_nz_flags(0);
        assert!(cpu.is_flag_set(MockCpu::ZERO));
        assert!(!cpu.is_flag_set(MockCpu::NEGATIVE));
    }

    #[test]
    fn test_update_nz_flags_negative() {
        let mut cpu = MockCpu::default();
        cpu.update_nz_flags(0b1000_0000);
        assert!(!cpu.is_flag_set(MockCpu::ZERO));
        assert!(cpu.is_flag_set(MockCpu::NEGATIVE));
    }

    #[test]
    fn test_update_nz_flags_regular_number() {
        let mut cpu = MockCpu::default();

        cpu.update_nz_flags(5);
        assert!(!cpu.is_flag_set(MockCpu::ZERO));
        assert!(!cpu.is_flag_set(MockCpu::NEGATIVE));
    }
}
