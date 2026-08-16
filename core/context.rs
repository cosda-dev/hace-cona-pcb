use alloc::{string::String, vec::Vec};

use super::types::{FahRecord, RacChannel, SepiRecord, SepiState};

#[derive(Debug, Clone, Default)]
pub struct DimSnapshot {
    pub actor: String,
    pub qpid: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Ruleset {
    pub allow_external: bool,
    pub max_budget: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Budget {
    pub limit: u64,
    pub used: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ExecutionContext {
    pub dim_snapshot: DimSnapshot,
    pub ruleset: Ruleset,
    pub budget: Budget,
    pub fan: String,
    pub channel: Option<RacChannel>,
    pub trace: Vec<String>,
    pub fah_chain: Vec<FahRecord>,
    pub sepi: Option<SepiRecord>,
}

impl ExecutionContext {
    pub fn trace_push(&mut self, msg: impl Into<String>) {
        self.trace.push(msg.into());
    }

    pub fn init_sepi(&mut self, id: u64, channel: RacChannel) {
        self.sepi = Some(SepiRecord {
            id,
            state: SepiState::Created,
            channel,
            qpid: self.dim_snapshot.qpid.clone(),
            fan: None,
            anchored_hash: None,
        });
    }

    pub fn set_sepi_state(&mut self, state: SepiState) {
        if let Some(sepi) = self.sepi.as_mut() {
            sepi.state = state;
        }
    }

    pub fn set_sepi_fan(&mut self, fan: &str) {
        if let Some(sepi) = self.sepi.as_mut() {
            sepi.fan = Some(fan.to_string());
        }
    }

    pub fn set_sepi_anchor(&mut self, anchored_hash: [u8; 32]) {
        if let Some(sepi) = self.sepi.as_mut() {
            sepi.anchored_hash = Some(anchored_hash);
        }
    }
}
