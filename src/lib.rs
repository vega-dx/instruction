mod decode;
mod register;

#[cfg(test)]
mod tests;

use std::fmt::Display;

use decode::Opcode;
use register::Register;
pub use types::DisplayFormat;

#[derive(Debug, Default)]
pub struct Instruction {
    #[expect(dead_code, reason = "only used for debug")]
    raw: u32,
    pub opcode: Opcode,
    display_format: DisplayFormat,
    pub rd: Option<Register>,
    pub rs1: Option<Register>,
    pub rs2: Option<Register>,
    pub imm: Option<i32>,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.display_format {
            DisplayFormat::Invalid => panic!("invalid display format"),
            DisplayFormat::RdImmOfRs1 => f.write_fmt(format_args!(
                "{} {}, {}({})",
                self.opcode,
                self.rd.unwrap(),
                self.imm.unwrap(),
                self.rs1.unwrap(),
            )),
            DisplayFormat::RdRs1Imm => f.write_fmt(format_args!(
                "{} {}, {}, {}",
                self.opcode,
                self.rd.unwrap(),
                self.rs1.unwrap(),
                self.imm.unwrap(),
            )),
            DisplayFormat::RdRs1Rs2 => f.write_fmt(format_args!(
                "{} {}, {}, {}",
                self.opcode,
                self.rd.unwrap(),
                self.rs1.unwrap(),
                self.rs2.unwrap(),
            )),
            DisplayFormat::Rs2ImmOfRs1 => f.write_fmt(format_args!(
                "{} {}, {}({})",
                self.opcode,
                self.rs2.unwrap(),
                self.imm.unwrap(),
                self.rs1.unwrap(),
            )),
        }
    }
}
