use std::fmt;

#[derive(Clone, Copy, Debug)]
pub enum Flag {
    Negative,
    Overflow,
    Unused,
    Break,
    Decimal,
    InterruptDisable,
    Zero,
    Carry,
}
impl Flag {
    pub fn index(&self) -> u8 {
        match self {
            Self::Negative => 7,
            Self::Overflow => 6,
            Self::Unused => 5,
            Self::Break => 4,
            Self::Decimal => 3,
            Self::InterruptDisable => 2,
            Self::Zero => 1,
            Self::Carry => 0,
        }
    }

    pub fn letter(&self, is_set: bool) -> char {
        match self {
            Self::Negative => {
                if is_set {
                    'N'
                } else {
                    'n'
                }
            }
            Self::Overflow => {
                if is_set {
                    'V'
                } else {
                    'v'
                }
            }
            Self::Unused => '-',
            Self::Break => {
                if is_set {
                    'B'
                } else {
                    'b'
                }
            }
            Self::Decimal => {
                if is_set {
                    'D'
                } else {
                    'd'
                }
            }
            Self::InterruptDisable => {
                if is_set {
                    'I'
                } else {
                    'i'
                }
            }
            Self::Zero => {
                if is_set {
                    'Z'
                } else {
                    'z'
                }
            }
            Self::Carry => {
                if is_set {
                    'C'
                } else {
                    'c'
                }
            }
        }
    }
}

pub const FLAGS: [Flag; 8] = [
    Flag::Negative,
    Flag::Overflow,
    Flag::Unused,
    Flag::Break,
    Flag::Decimal,
    Flag::InterruptDisable,
    Flag::Zero,
    Flag::Carry,
];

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

    pub fn is_set(&self, flag: Flag) -> bool {
        // Shift all bits to the right and keep 1
        let bit = (self.byte >> flag.index()) & 1;
        // Checks if bit is set
        bit != 0
    }

    pub fn set(&mut self, flag: Flag) {
        self.byte |= 1u8 << flag.index();
    }

    pub fn clear(&mut self, flag: Flag) {
        self.byte &= !(1u8 << flag.index());
    }

    pub fn assign(&mut self, flag: Flag, value: bool) {
        if value {
            self.set(flag);
        } else {
            self.clear(flag);
        }
    }

    pub fn update_zn(&mut self, result_byte: u8) {
        self.assign(Flag::Zero, result_byte == 0x00);
        self.assign(Flag::Negative, result_byte >= 0x80);
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut byte = String::new();

        for flag in FLAGS {
            byte.push(flag.letter(self.is_set(flag)));
        }

        write!(f, "{}", byte)
    }
}
