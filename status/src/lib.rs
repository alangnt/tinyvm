pub fn get(byte: u8, index: u8) -> bool {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        // Shift all bits to the right and keep 1
        let bit = (byte >> index) & 1;
        // Checks if bit is set
        bit != 0
    }
}

pub fn set(byte: &mut u8, index: u8) -> u8 {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte |= 1u8 << index;
        *byte
    }
}

pub fn clear(byte: &mut u8, index: u8) -> u8 {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte &= !(1u8 << index);
        *byte
    }
}

pub fn toggle(byte: &mut u8, index: u8) -> u8 {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte ^= 1u8 << index;
        *byte
    }
}

pub fn count(byte: u8) -> u8 {
    let mut count: u8 = 0;

    for index in 0..8 {
        if get(byte, index) {
            count += 1;
        }
    }

    count
}

pub fn format(byte: u8) -> String {
    let binary_byte = format!("{byte:08b}");
    binary_byte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_bit_is_set() {
        let bit: u8 = 0x41;

        // Get bit at index 0
        let bit_index_0 = get(bit, 0);
        assert_eq!(bit_index_0, true);

        // Get bit at index 2
        let bit_index_2 = get(bit, 2);
        assert_eq!(bit_index_2, false);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn get_bit_index_out_of_bounds() {
        // Get bit with an out of bounds index
        get(0x41, 8);
    }

    #[test]
    fn set_bit() {
        let mut byte: u8 = 0x41;

        // Set bit at index 1 to 1
        let mut byte: u8 = set(&mut byte, 1);
        assert_eq!(byte, 0x43);

        // Set bit at index 2 to 1
        // while reusing the same byte
        let mut byte: u8 = set(&mut byte, 2);
        assert_eq!(byte, 0x47);

        // Set same bit as step before
        // should be left unchanged
        let byte: u8 = set(&mut byte, 2);
        assert_eq!(byte, 0x47);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn set_bit_index_out_of_bounds() {
        let mut byte: u8 = 0x41;

        // Set bit with an out of bounds index
        set(&mut byte, 8);
    }

    #[test]
    fn clear_bit() {
        let mut byte: u8 = 0x41;

        // Clear bit at index 0
        let mut byte: u8 = clear(&mut byte, 0);
        assert_eq!(byte, 0x40);

        // Clear bit at index 6
        // while reusing the same byte
        let mut byte: u8 = clear(&mut byte, 6);
        assert_eq!(byte, 0x00);

        // Clear same bit as step before
        // should be left unchanged
        let byte: u8 = clear(&mut byte, 6);
        assert_eq!(byte, 0x00);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn clear_bit_index_out_of_bounds() {
        let mut byte: u8 = 0x41;

        // Set bit with an out of bounds index
        clear(&mut byte, 8);
    }

    #[test]
    fn toggle_bit() {
        let mut byte: u8 = 0x41;

        // Toggle bit at index 0
        let mut byte: u8 = toggle(&mut byte, 0);
        assert_eq!(byte, 0x40);

        // Toggle bit at index 1
        // while reusing the same byte
        let mut byte: u8 = toggle(&mut byte, 1);
        assert_eq!(byte, 0x42);

        // Toggle same bit as step before
        // should get back to the byte from
        // two steps before
        let byte: u8 = toggle(&mut byte, 1);
        assert_eq!(byte, 0x40);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn toggle_bit_index_out_of_bounds() {
        let mut byte: u8 = 0x41;

        // Toggle bit with an out of bounds index
        toggle(&mut byte, 8);
    }

    #[test]
    fn count_bits_set() {
        let first_byte: u8 = 0x41;
        let second_byte: u8 = 0x59;

        // Count bits that are set
        // from a first byte
        let first_byte_count = count(first_byte);
        assert_eq!(first_byte_count, 2);

        // Count bits that are set
        // from a second byte
        let second_byte_count = count(second_byte);
        assert_eq!(second_byte_count, 4);
    }

    #[test]
    fn format_byte_to_binary() {
        let first_byte: u8 = 0x41;
        let second_byte: u8 = 0x59;

        // Count bits that are set
        // from a first byte
        let format_first_byte = format(first_byte);
        assert_eq!(format_first_byte, "01000001");

        // Count bits that are set
        // from a second byte
        let format_second_byte = format(second_byte);
        assert_eq!(format_second_byte, "01011001");
    }
}
