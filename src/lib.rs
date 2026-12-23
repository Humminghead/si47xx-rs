//! A hardware-agnostic Rust driver for the Silicon Labs Si4743 AM/FM receiver.
#![cfg_attr(not(test), no_std)]

mod bitflags;

pub mod rds;
pub mod response;
pub mod si47xx;
