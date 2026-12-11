#[derive(Default)]
pub struct Status {
    pub byte: u8,
}

impl Status {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_set(&self, index: u8) -> bool {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            // Shift all bits to the right and keep 1
            let bit = (self.byte >> index) & 1;
            // Checks if bit is set
            bit != 0
        }
    }

    pub fn set(&mut self, index: u8) -> u8 {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            self.byte |= 1u8 << index;
            self.byte
        }
    }

    pub fn clear(&mut self, index: u8) -> u8 {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            self.byte &= !(1u8 << index);
            self.byte
        }
    }

    pub fn toggle(&mut self, index: u8) -> u8 {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            self.byte ^= 1u8 << index;
            self.byte
        }
    }

    pub fn count(&self) -> u8 {
        let mut count: u8 = 0;

        for index in 0..8 {
            if self.is_set(index) {
                count += 1;
            }
        }

        count
    }

    pub fn format(&self) -> String {
        let byte = self.byte;

        let binary_byte = format!("{byte:08b}");
        binary_byte
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_bit_set() {
        let mut status: Status = Status::new();
        status.byte = 0x41;

        // Is bit at index 0 set
        let bit_index_0 = status.is_set(0);
        assert!(bit_index_0);

        // Is bit at index 2 set
        let bit_index_2 = status.is_set(2);
        assert!(!bit_index_2);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn is_bit_set_index_out_of_bounds() {
        let status: Status = Status::new();

        // Is bit with an out of bounds index set
        status.is_set(8);
    }

    #[test]
    fn set_bit() {
        let mut status: Status = Status::new();
        status.byte = 0x41;

        // Set bit at index 1 to 1
        let byte: u8 = status.set(1);
        assert_eq!(byte, 0x43);

        // Set bit at index 2 to 1
        // while reusing the same byte
        let byte: u8 = status.set(2);
        assert_eq!(byte, 0x47);

        // Set same bit as step before
        // should be left unchanged
        let byte: u8 = status.set(2);
        assert_eq!(byte, 0x47);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn set_bit_index_out_of_bounds() {
        let mut status: Status = Status::new();

        // Set bit with an out of bounds index
        status.set(8);
    }

    #[test]
    fn clear_bit() {
        let mut status: Status = Status::new();
        status.byte = 0x41;

        // Clear bit at index 0
        let byte: u8 = status.clear(0);
        assert_eq!(byte, 0x40);

        // Clear bit at index 6
        // while reusing the same byte
        let byte: u8 = status.clear(6);
        assert_eq!(byte, 0x00);

        // Clear same bit as step before
        // should be left unchanged
        let byte: u8 = status.clear(6);
        assert_eq!(byte, 0x00);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn clear_bit_index_out_of_bounds() {
        let mut status: Status = Status::new();

        // Set bit with an out of bounds index
        status.clear(8);
    }

    #[test]
    fn toggle_bit() {
        let mut status: Status = Status::new();
        status.byte = 0x41;

        // Toggle bit at index 0
        let byte: u8 = status.toggle(0);
        assert_eq!(byte, 0x40);

        // Toggle bit at index 1
        // while reusing the same byte
        let byte: u8 = status.toggle(1);
        assert_eq!(byte, 0x42);

        // Toggle same bit as step before
        // should get back to the byte from
        // two steps before
        let byte: u8 = status.toggle(1);
        assert_eq!(byte, 0x40);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn toggle_bit_index_out_of_bounds() {
        let mut status: Status = Status::new();

        // Toggle bit with an out of bounds index
        status.toggle(8);
    }

    #[test]
    fn count_bits_set() {
        let mut first_status: Status = Status::new();
        first_status.byte = 0x41;
        let mut second_status: Status = Status::new();
        second_status.byte = 0x59;

        // Count bits that are set
        // from a first byte
        let first_byte_count = first_status.count();
        assert_eq!(first_byte_count, 2);

        // Count bits that are set
        // from a second byte
        let second_byte_count = second_status.count();
        assert_eq!(second_byte_count, 4);
    }

    #[test]
    fn format_byte_to_binary() {
        let mut first_status: Status = Status::new();
        first_status.byte = 0x41;
        let mut second_status: Status = Status::new();
        second_status.byte = 0x59;

        // Count bits that are set
        // from a first byte
        let format_first_byte = first_status.format();
        assert_eq!(format_first_byte, "01000001");

        // Count bits that are set
        // from a second byte
        let format_second_byte = second_status.format();
        assert_eq!(format_second_byte, "01011001");
    }

    #[test]
    fn build_empty_constructor_with_byte_0() {
        let status: Status = Status::new();

        assert_eq!(status.byte, 0x00);
    }
}
