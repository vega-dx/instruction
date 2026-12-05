use std::fmt::Display;

#[derive(Debug)]
pub enum Opcode {
    Addi,
    Lb,
    Lbu,
    Ld,
    Lh,
    Lhu,
    Lw,
    Lwu,
}

impl Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Addi => f.write_str("addi"),
            Self::Lb => f.write_str("lb"),
            Self::Lbu => f.write_str("lbu"),
            Self::Ld => f.write_str("ld"),
            Self::Lh => f.write_str("lh"),
            Self::Lhu => f.write_str("lhu"),
            Self::Lw => f.write_str("lw"),
            Self::Lwu => f.write_str("lwu"),
        }
    }
}
