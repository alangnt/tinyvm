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

pub fn set(byte: &mut u8, index: u8) {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte |= 1u8 << index;
    }
}

pub fn clear(byte: &mut u8, index: u8) {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte &= !(1u8 << index);
    }
}

pub fn toggle(byte: &mut u8, index: u8) {
    if index > 7 {
        panic!("index out of bounds");
    } else {
        *byte ^= 1u8 << index;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_bit() {
        let bit: u8 = 0b0100_0001;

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
        get(0b0100_0001, 8);
    }

    #[test]
    fn set_bit() {
        let mut bit: u8 = 0b0100_0001;

        // Set bit at index 1 to 1
        set(&mut bit, 1);
        assert_eq!(bit, 0b0100_0011);

        // Set bit at index 2 to 1
        // while reusing the same byte
        set(&mut bit, 2);
        assert_eq!(bit, 0b0100_0111);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn set_bit_index_out_of_bounds() {
        let mut bit: u8 = 0b0100_0001;

        // Set bit with an out of bounds index
        set(&mut bit, 8);
    }

    #[test]
    fn clear_bit() {
        let mut bit: u8 = 0b0100_0001;

        // Clear bit at index 0
        clear(&mut bit, 0);
        assert_eq!(bit, 0b0100_0000);

        // Clear bit at index 6
        // while reusing the same byte
        clear(&mut bit, 6);
        assert_eq!(bit, 0b0000_0000);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn clear_bit_index_out_of_bounds() {
        let mut bit: u8 = 0b0100_0001;

        // Set bit with an out of bounds index
        clear(&mut bit, 8);
    }

    #[test]
    fn toggle_bit() {
        let mut bit: u8 = 0b0100_0001;

        // Toggle bit at index 0
        toggle(&mut bit, 0);
        assert_eq!(bit, 0b0100_0000);

        // Toggle bit at index 1
        // while reusing the same byte
        toggle(&mut bit, 1);
        assert_eq!(bit, 0b0100_0010);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn toggle_bit_index_out_of_bounds() {
        let mut bit: u8 = 0b0100_0001;

        // Toggle bit with an out of bounds index
        toggle(&mut bit, 8);
    }

    #[test]
    fn count_bits_set() {
        let first_byte: u8 = 0b0100_0001;
        let second_byte: u8 = 0b0101_1001;

        // Count bits that are set
        // from a first byte
        let first_byte_count = count(first_byte);
        assert_eq!(first_byte_count, 2);

        // Count bits that are set
        // from a second byte
        let second_byte_count = count(second_byte);
        assert_eq!(second_byte_count, 4);
    }
}
