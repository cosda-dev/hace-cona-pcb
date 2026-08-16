use alloc::{boxed::Box, string::String, vec::Vec};

use super::{
    backbone::Backbone,
    context::ExecutionContext,
    default_hp::{AfterHp, ExecuteHp, GateHp, PortHp, PreHp},
    kernel::PcbKernel,
    pipeline::HpPipeline,
    registry::PcbRegistry,
    types::{Alr, HpError, RacChannel, RawBuffer},
};

pub struct PcbOrchestrator {
    pub registry: PcbRegistry,
    pub kernel: PcbKernel,
}

impl PcbOrchestrator {
    pub fn new(backbone: Backbone, fans: &[&str]) -> Self {
        let mut registry = PcbRegistry::default();
        registry.register_many(fans);

        Self {
            registry,
            kernel: PcbKernel { backbone },
        }
    }

    pub fn dispatch(&self, fan: &str, payload: String) -> Result<String, String> {
        if !self.registry.contains(fan) {
            return Err(format!("FAN not registered on PCB: {fan}"));
        }

        let mut bytes = Vec::new();
        bytes.extend_from_slice(fan.as_bytes());
        bytes.extend_from_slice(b"|");
        bytes.extend_from_slice(payload.as_bytes());

        let raw = RawBuffer {
            bytes,
            channel: RacChannel::Raci,
        };

        let mut ctx = ExecutionContext::default();
        ctx.ruleset.allow_external = true;
        ctx.budget.limit = 1_000_000;

        let pipeline = HpPipeline {
            port: Box::new(PortHp),
            pre: Box::new(PreHp),
            execute: Box::new(ExecuteHp { kernel: self.kernel }),
            after: Box::new(AfterHp),
            gate: Box::new(GateHp),
        };

        let alr = pipeline.run(raw, &mut ctx).map_err(to_msg)?;
        String::from_utf8(alr.payload).map_err(|_| "invalid utf8 payload".to_string())
    }

    pub fn dispatch_raw(
        &self,
        raw: RawBuffer,
        mut ctx: ExecutionContext,
    ) -> Result<(Alr, ExecutionContext), HpError> {
        let pipeline = HpPipeline {
            port: Box::new(PortHp),
            pre: Box::new(PreHp),
            execute: Box::new(ExecuteHp { kernel: self.kernel }),
            after: Box::new(AfterHp),
            gate: Box::new(GateHp),
        };

        let alr = pipeline.run(raw, &mut ctx)?;
        Ok((alr, ctx))
    }
}

fn to_msg(err: HpError) -> String {
    match err {
        HpError::InvalidInput => "invalid input".to_string(),
        HpError::Unauthorized => "unauthorized".to_string(),
        HpError::FanNotFound => "fan not found".to_string(),
        HpError::BudgetExceeded => "budget exceeded".to_string(),
        HpError::RuleViolation => "rule violation".to_string(),
        HpError::Failed(msg) => msg.to_string(),
    }
}
