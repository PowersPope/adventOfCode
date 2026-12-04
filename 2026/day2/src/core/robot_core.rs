#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RobotCode {
   R,
   O,
   Y,
   G,
   B,
   V,
}

impl RobotCode {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::R),
            'o' => Some(Self::O),
            'y' => Some(Self::Y),
            'g' => Some(Self::G),
            'b' => Some(Self::B),
            'v' => Some(Self::V),
            _ => None,
        }
    }

    pub fn value(self) -> i64 {
        match self {
            Self::R => 1,
            Self::O => 2,
            Self::Y => 3,
            Self::G => 4,
            Self::B => 5,
            Self::V => 6,
        }
    }
}
