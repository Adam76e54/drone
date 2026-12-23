//! The part of the firmware that never touches a register.
//!
//! The drone runs this code, and so does your PC: `cargo test` in this folder needs no board.
#![no_std]

pub mod clock;
pub mod comms;
pub mod control;
pub mod maths;
pub mod status;
