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

#[test]
fn ld() {
    let word = assemble!(
        ld a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(word).unwrap();
    assert_eq!(instruction.to_string(), "ld a0, 42(a1)");
}

#[test]
fn lw() {
    let word = assemble!(
        lw a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(word).unwrap();
    assert_eq!(instruction.to_string(), "lw a0, 42(a1)");
}
