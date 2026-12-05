use super::{DisplayFormat, Instruction, Opcode, Register};

impl super::Instruction {
    #[must_use]
    pub fn decode(raw: u32) -> Option<Self> {
        match raw & 0x707f {
            0x0003 => Some(Instruction::decode_lb(raw)),
            0x0013 => Some(Instruction::decode_addi(raw)),
            0x1003 => Some(Instruction::decode_lh(raw)),
            0x2003 => Some(Instruction::decode_lw(raw)),
            0x3003 => Some(Instruction::decode_ld(raw)),
            0x4003 => Some(Instruction::decode_lbu(raw)),
            0x5003 => Some(Instruction::decode_lhu(raw)),
            0x6003 => Some(Instruction::decode_lwu(raw)),
            _ => None,
        }
    }

    fn parse_rd(raw: u32) -> Register {
        Register::try_from((raw >> 7) & 0x1Fu32).unwrap()
    }

    fn parse_rs1(raw: u32) -> Register {
        Register::try_from((raw >> 15) & 0x1Fu32).unwrap()
    }

    fn parse_imm12(raw: u32) -> i32 {
        raw.cast_signed() >> 20
    }

    fn decode_addi(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Addi,
            print_format: DisplayFormat::RdRs1Imm,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lb(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lb,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lbu(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lbu,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_ld(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Ld,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lh(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lh,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lhu(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lhu,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lw(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lw,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }

    fn decode_lwu(raw: u32) -> Self {
        Self {
            raw,
            opcode: Opcode::Lwu,
            print_format: DisplayFormat::RdImmOfRs1,
            rd: Some(Self::parse_rd(raw)),
            rs1: Some(Self::parse_rs1(raw)),
            imm: Some(Self::parse_imm12(raw)),
        }
    }
}
