pub fn get(byte: u8, index: u8) -> u8 {
    if index > 7 {
        panic!("Index is out of range.");
    } else {
        // Shift all bits to the right and keep 1
        let bit = (byte >> index) & 1;
        bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_bit() {
        let bit_1 = get(0b0100_0001, 0);
        assert_eq!(bit_1, 1);

        let bit_0 = get(0b0100_0001, 2);
        assert_eq!(bit_0, 0);
    }
}
