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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_bit() {
        let bit_1 = get(0b0100_0001, 0);
        assert_eq!(bit_1, true);

        let bit_0 = get(0b0100_0001, 2);
        assert_eq!(bit_0, false);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn get_bit_index_out_of_bounds() {
        get(0b0100_0001, 8);
    }
}
