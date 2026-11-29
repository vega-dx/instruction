mod decode;
mod opcode;
mod register;

use std::fmt::Display;

use opcode::Opcode;
use register::Register;

#[derive(Debug)]
enum DisplayFormat {
    RdRs1Imm,
}

#[derive(Debug)]
pub struct Instruction {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let instruction = Instruction::decode(0xFD658513).unwrap();
        println!("{instruction} {instruction:?}");
    }
}
