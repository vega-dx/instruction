use super::{Instruction, Opcode, DisplayFormat, Register};

impl super::Instruction {
    #[must_use]
    pub fn decode(word: u32) -> Option<Self> {
        match word & 0x707f {
            0x13 => Some(Instruction::decode_addi(word)),
            _ => None,
        }
    }

    fn parse_rd(word: u32) -> Register {
        Register::try_from((word >> 7) & 0x1Fu32).unwrap()
    }

    fn parse_rs1(word: u32) -> Register {
        Register::try_from((word >> 15) & 0x1Fu32).unwrap()
    }

    fn parse_imm12(word: u32) -> i32 {
        i32::try_from(word).unwrap() >> 20
    }

    fn decode_addi(word: u32) -> Self {
        Self {
            raw: word,
            opcode: Opcode::Addi,
            print_format: DisplayFormat::RdRs1Imm,
            rd: Some(Self::parse_rd(word)),
            rs1: Some(Self::parse_rs1(word)),
            imm: Some(Self::parse_imm12(word)),
        }
    }
}
