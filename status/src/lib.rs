#[derive(Default)]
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

    pub fn assign(&mut self, index: u8, value: bool) -> u8 {
        if index > 7 {
            panic!("index out of bounds");
        } else {
            if value {
                self.set(index)
            } else {
                self.clear(index)
            }
        }
    }
}
