use super::{DisplayFormat, Instruction, Opcode, Register};

impl super::Instruction {
    #[must_use]
    pub fn decode(word: u32) -> Option<Self> {
        match word & 0x707f {
            0x0013 => Some(Instruction::decode_addi(word)),
            0x3003 => Some(Instruction::decode_ld(word)),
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
        word.cast_signed() >> 20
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

    fn decode_ld(word: u32) -> Self {
        Self {
            raw: word,
            opcode: Opcode::Ld,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(word)),
            rs1: Some(Self::parse_rs1(word)),
            imm: Some(Self::parse_imm12(word)),
        }
    }
}
