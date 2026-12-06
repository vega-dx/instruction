use super::{DisplayFormat, Register};
use macros::instructions;

instructions!(
    0x707F, 0x0003, lb rd, imm12(rs1);
    0x707F, 0x0013, addi rd, rs1, imm12;
    0x707F, 0x001B, addiw rd, rs1, imm12;
    0x707F, 0x0023, sb rs2, imm12split(rs1);
    0x707F, 0x1003, lh rd, imm12(rs1);
    0x707F, 0x1023, sh rs2, imm12split(rs1);
    0x707F, 0x2003, lw rd, imm12(rs1);
    0x707F, 0x2023, sw rs2, imm12split(rs1);
    0x707F, 0x3003, ld rd, imm12(rs1);
    0x707F, 0x3023, sd rs2, imm12split(rs1);
    0x707F, 0x4003, lbu rd, imm12(rs1);
    0x707F, 0x5003, lhu rd, imm12(rs1);
    0x707F, 0x6003, lwu rd, imm12(rs1);
    0xFE00707F, 0x00000033, add rd, rs1, rs2;
    0xFE00707F, 0x0000003B, addw rd, rs1, rs2;
);

impl super::Instruction {
    fn parse_rd(raw: u32) -> Register {
        Register::try_from((raw >> 7) & 0x1Fu32).unwrap()
    }

    fn parse_rs1(raw: u32) -> Register {
        Register::try_from((raw >> 15) & 0x1Fu32).unwrap()
    }

    fn parse_rs2(raw: u32) -> Register {
        Register::try_from((raw >> 20) & 0x1Fu32).unwrap()
    }

    fn parse_imm12(raw: u32) -> i32 {
        raw.cast_signed() >> 20
    }

    fn parse_imm12split(raw: u32) -> i32 {
        (raw & 0xFE00_0000u32 | (raw & 0x0000_0F10u32) << 13).cast_signed() >> 20
    }
}
