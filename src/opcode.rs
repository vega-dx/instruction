use std::fmt::Display;

#[derive(Debug)]
pub enum Opcode {
    Addi,
    Ld,
    Lh,
    Lw,
    Lwu,
}

impl Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Addi => f.write_str("addi"),
            Self::Ld => f.write_str("ld"),
            Self::Lh => f.write_str("lh"),
            Self::Lw => f.write_str("lw"),
            Self::Lwu => f.write_str("lwu"),
        }
    }
}
