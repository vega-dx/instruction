use std::fmt::{Debug, Display};

use anyhow::anyhow;

#[derive(Clone, Copy)]
pub enum Register {
    Zero = 0,
    RA = 1,
    SP = 2,
    GP = 3,
    TP = 4,
    T0 = 5,
    T1 = 6,
    T2 = 7,
    S0 = 8,
    S1 = 9,
    A0 = 10,
    A1 = 11,
    A2 = 12,
    A3 = 13,
    A4 = 14,
    A5 = 15,
    A6 = 16,
    A7 = 17,
    S2 = 18,
    S3 = 19,
    S4 = 20,
    S5 = 21,
    S6 = 22,
    S7 = 23,
    S8 = 24,
    S9 = 25,
    S10 = 26,
    S11 = 27,
    T3 = 28,
    T4 = 29,
    T5 = 30,
    T6 = 31,
}

impl TryFrom<u32> for Register {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value < 32 {
            Ok(unsafe { std::mem::transmute::<u8, Register>(u8::try_from(value).unwrap()) })
        } else {
            Err(anyhow!("Register value {value} out of range"))
        }
    }
}

impl Debug for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("x{}", *self as u8))
    }
}

impl Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Zero => f.write_str("zero"),
            Self::RA => f.write_str("ra"),
            Self::SP => f.write_str("sp"),
            Self::GP => f.write_str("gp"),
            Self::TP => f.write_str("tp"),
            Self::T0 => f.write_str("t0"),
            Self::T1 => f.write_str("t1"),
            Self::T2 => f.write_str("t2"),
            Self::S0 => f.write_str("s0"),
            Self::S1 => f.write_str("s1"),
            Self::A0 => f.write_str("a0"),
            Self::A1 => f.write_str("a1"),
            Self::A2 => f.write_str("a2"),
            Self::A3 => f.write_str("a3"),
            Self::A4 => f.write_str("a4"),
            Self::A5 => f.write_str("a5"),
            Self::A6 => f.write_str("a6"),
            Self::A7 => f.write_str("a7"),
            Self::S2 => f.write_str("s2"),
            Self::S3 => f.write_str("s3"),
            Self::S4 => f.write_str("s4"),
            Self::S5 => f.write_str("s5"),
            Self::S6 => f.write_str("s6"),
            Self::S7 => f.write_str("s7"),
            Self::S8 => f.write_str("s8"),
            Self::S9 => f.write_str("s9"),
            Self::S10 => f.write_str("s10"),
            Self::S11 => f.write_str("s11"),
            Self::T3 => f.write_str("t3"),
            Self::T4 => f.write_str("t4"),
            Self::T5 => f.write_str("t5"),
            Self::T6 => f.write_str("t6"),
        }
    }
}
