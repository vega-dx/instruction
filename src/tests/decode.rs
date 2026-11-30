use crate::*;
use assemble::assemble;

#[test]
fn addi() {
    let word = assemble!(
        addi a0, a1, -42;
    )[0];
    let instruction = Instruction::decode(word).unwrap();
    assert_eq!(instruction.to_string(), "addi a0, a1, -42");
}
