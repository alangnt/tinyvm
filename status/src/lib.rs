use std::fmt;

enum Flag {
    Negative,
    Overflow,
    Unused,
    Break,
    Decimal,
    InterruptDisable,
    Zero,
    Carry,
}
const FLAGS: [char; 8] = ['N', 'V', '-', 'B', 'D', 'I', 'Z', 'C'];

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub struct Status {
    byte: u8,
}

impl Status {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_byte(byte: u8) -> Self {
        Self { byte }
    }

    pub fn get(&self) -> u8 {
        self.byte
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

    pub fn set(&mut self, index: u8) {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            self.byte |= 1u8 << index;
        }
    }

    pub fn clear(&mut self, index: u8) {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            self.byte &= !(1u8 << index);
        }
    }

    pub fn assign(&mut self, index: u8, value: bool) {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            if value {
                self.set(index);
            } else {
                self.clear(index);
            }
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut byte = String::new();

        for i in (0..=7).rev() {
            if self.is_set(i) {
                byte.push('C');
            } else {
                byte.push('c');
            }
        }

        write!(f, "{}", byte)
    }
}
