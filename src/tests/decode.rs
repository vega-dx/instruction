use crate::*;
use assemble::assemble;

#[test]
fn addi() {
    let raw = assemble!(
        addi a0, a1, -42;
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "addi a0, a1, -42");
}

#[test]
fn lb() {
    let raw = assemble!(
        lb a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lb a0, 42(a1)");
}

#[test]
fn lbu() {
    let raw = assemble!(
        lbu a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lbu a0, 42(a1)");
}

#[test]
fn ld() {
    let raw = assemble!(
        ld a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "ld a0, 42(a1)");
}

#[test]
fn lh() {
    let raw = assemble!(
        lh a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lh a0, 42(a1)");
}

#[test]
fn lhu() {
    let raw = assemble!(
        lhu a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lhu a0, 42(a1)");
}

#[test]
fn lw() {
    let raw = assemble!(
        lw a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lw a0, 42(a1)");
}

#[test]
fn lwu() {
    let raw = assemble!(
        lwu a0, 42(a1);
    )[0];
    let instruction = Instruction::decode(raw).unwrap();
    assert_eq!(instruction.to_string(), "lwu a0, 42(a1)");
}
