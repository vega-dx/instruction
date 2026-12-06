use crate::*;
use assemble::assemble;
use macros::round_trip_instruction;

round_trip_instruction!(add a0, a1, a2);
round_trip_instruction!(addi a0, a1, -42);
round_trip_instruction!(addiw a0, a1, 42);
round_trip_instruction!(addw a0, a1, a2);
round_trip_instruction!(lb a0, 42(a1));
round_trip_instruction!(lbu a0, 42(a1));
round_trip_instruction!(ld a0, 42(a1));
round_trip_instruction!(lh a0, 42(a1));
round_trip_instruction!(lhu a0, 42(a1));
round_trip_instruction!(lw a0, 42(a1));
round_trip_instruction!(lwu a0, 42(a1));
round_trip_instruction!(sb a1, 42(a0));
round_trip_instruction!(sd a1, -42(a0));
round_trip_instruction!(sh a1, 42(a0));
round_trip_instruction!(sw a1, 42(a0));
