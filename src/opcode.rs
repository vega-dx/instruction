use std::fmt::Display;

#[derive(Debug)]
pub enum Opcode {
    Addi,
}

impl Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Addi => f.write_str("addi"),
        }
    }
}
