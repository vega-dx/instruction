mod decode;
mod opcode;
mod register;

#[cfg(test)]
mod tests;

use std::fmt::Display;

use opcode::Opcode;
use register::Register;

#[derive(Debug)]
enum DisplayFormat {
    RdImmOfRs1,
    RdRs1Imm,
}

#[derive(Debug)]
pub struct Instruction {
    #[expect(dead_code, reason = "only used for debug")]
    raw: u32,
    pub opcode: Opcode,
    print_format: DisplayFormat,
    pub rd: Option<Register>,
    pub rs1: Option<Register>,
    pub imm: Option<i32>,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.print_format {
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
                self.imm.unwrap()
            )),
        }
    }
}
