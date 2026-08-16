use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HpType {
    Port,
    Pre,
    Execute,
    After,
    Gate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacChannel {
    Raci,
    Racin,
    Racex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FahStage {
    Fah,
    Fahc,
    Fahr,
    Faha,
    Fahi,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FahRecord {
    pub stage: FahStage,
    pub hash: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawBuffer {
    pub bytes: Vec<u8>,
    pub channel: RacChannel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RcEntry {
    pub fan: String,
    pub payload: Vec<u8>,
    pub channel: RacChannel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionResult {
    pub fan: String,
    pub payload: Vec<u8>,
    pub usage: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlrDraft {
    pub fan: String,
    pub payload: Vec<u8>,
    pub trace: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alr {
    pub fan: String,
    pub payload: Vec<u8>,
    pub sealed: bool,
    pub anchored: bool,
    pub sepi_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SepiState {
    Created,
    Ported,
    Prepared,
    Executed,
    Drafted,
    Committed,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SepiRecord {
    pub id: u64,
    pub state: SepiState,
    pub channel: RacChannel,
    pub qpid: String,
    pub fan: Option<String>,
    pub anchored_hash: Option<[u8; 32]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HpError {
    InvalidInput,
    Unauthorized,
    FanNotFound,
    BudgetExceeded,
    RuleViolation,
    Failed(&'static str),
}
