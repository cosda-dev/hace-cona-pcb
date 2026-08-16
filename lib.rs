#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod core;
pub mod solder;

pub use core::backbone::{Backbone, Circuit, PcbError};
pub use core::context::ExecutionContext;
pub use core::orch::PcbOrchestrator;
pub use core::types::{Alr, HpError, RacChannel, RawBuffer, SepiRecord, SepiState};
