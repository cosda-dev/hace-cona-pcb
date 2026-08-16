use alloc::{boxed::Box, string::String};

use super::{
    context::ExecutionContext,
    hookpoint::Hookpoint,
    types::{Alr, AlrDraft, ExecutionResult, HpError, RcEntry, RawBuffer, SepiState},
};

pub struct HpPipeline {
    pub port: Box<dyn Hookpoint<RawBuffer, RcEntry>>,
    pub pre: Box<dyn Hookpoint<RcEntry, RcEntry>>,
    pub execute: Box<dyn Hookpoint<RcEntry, ExecutionResult>>,
    pub after: Box<dyn Hookpoint<ExecutionResult, AlrDraft>>,
    pub gate: Box<dyn Hookpoint<AlrDraft, Alr>>,
}

impl HpPipeline {
    pub fn run(&self, input: RawBuffer, ctx: &mut ExecutionContext) -> Result<Alr, HpError> {
        let exec = || -> Result<Alr, HpError> {
            let entry = self.port.run(input, ctx)?;
            let prepared = self.pre.run(entry, ctx)?;
            let result = self.execute.run(prepared, ctx)?;
            let draft = self.after.run(result, ctx)?;
            self.gate.run(draft, ctx)
        };

        match exec() {
            Ok(alr) => Ok(alr),
            Err(err) => {
                ctx.set_sepi_state(SepiState::Rejected);
                ctx.trace_push("pipeline:rejected");
                Err(err)
            }
        }
    }
}

pub fn infer_fan(payload: &[u8]) -> String {
    let as_text = core::str::from_utf8(payload).unwrap_or_default();
    if let Some((fan, _)) = as_text.split_once('|') {
        if !fan.is_empty() {
            return fan.to_string();
        }
    }
    "core.echo".to_string()
}
