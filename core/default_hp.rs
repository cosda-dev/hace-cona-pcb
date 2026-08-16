use super::{
    context::ExecutionContext,
    hookpoint::Hookpoint,
    kernel::PcbKernel,
    pipeline::infer_fan,
    types::{
        Alr, AlrDraft, ExecutionResult, FahRecord, FahStage, HpError, RacChannel, RcEntry,
        RawBuffer, SepiState,
    },
};

pub struct PortHp;
pub struct PreHp;
pub struct ExecuteHp {
    pub kernel: PcbKernel,
}
pub struct AfterHp;
pub struct GateHp;

impl Hookpoint<RawBuffer, RcEntry> for PortHp {
    fn id(&self) -> &'static str {
        "HP_PORT"
    }

    fn handle(&self, input: RawBuffer, ctx: &mut ExecutionContext) -> Result<RcEntry, HpError> {
        if input.bytes.is_empty() {
            return Err(HpError::InvalidInput);
        }

        if ctx.sepi.is_none() {
            ctx.init_sepi(build_sepi_id(&input.bytes, &ctx.dim_snapshot.qpid), input.channel);
        }

        let fan = infer_fan(&input.bytes);
        ctx.fan = fan.clone();
        ctx.channel = Some(input.channel);
        ctx.set_sepi_fan(&fan);
        ctx.set_sepi_state(SepiState::Ported);
        ctx.trace_push("port:entry");
        push_fah(ctx, FahStage::Fah, &input.bytes);

        Ok(RcEntry {
            fan,
            payload: input.bytes,
            channel: input.channel,
        })
    }
}

impl Hookpoint<RcEntry, RcEntry> for PreHp {
    fn id(&self) -> &'static str {
        "HP_PRE"
    }

    fn handle(&self, input: RcEntry, ctx: &mut ExecutionContext) -> Result<RcEntry, HpError> {
        if matches!(input.channel, RacChannel::Racex) && !ctx.ruleset.allow_external {
            return Err(HpError::Unauthorized);
        }
        ctx.set_sepi_state(SepiState::Prepared);
        ctx.trace_push("pre:ruleset_compiled");
        push_fah(ctx, FahStage::Fahc, &input.payload);
        Ok(input)
    }
}

impl Hookpoint<RcEntry, ExecutionResult> for ExecuteHp {
    fn id(&self) -> &'static str {
        "HP_EXECUTE"
    }

    fn handle(&self, input: RcEntry, ctx: &mut ExecutionContext) -> Result<ExecutionResult, HpError> {
        let usage = input.payload.len() as u64;
        if ctx.budget.limit > 0 && (ctx.budget.used + usage) > ctx.budget.limit {
            return Err(HpError::BudgetExceeded);
        }

        let out = self
            .kernel
            .execute(&input.fan, input.payload)
            .map_err(|_| HpError::FanNotFound)?;

        ctx.set_sepi_state(SepiState::Executed);
        ctx.budget.used = ctx.budget.used.saturating_add(usage);
        ctx.trace_push("execute:kernel");
        push_fah(ctx, FahStage::Fahr, &out);

        Ok(ExecutionResult {
            fan: input.fan,
            payload: out,
            usage,
        })
    }
}

impl Hookpoint<ExecutionResult, AlrDraft> for AfterHp {
    fn id(&self) -> &'static str {
        "HP_AFTER"
    }

    fn handle(&self, input: ExecutionResult, ctx: &mut ExecutionContext) -> Result<AlrDraft, HpError> {
        ctx.set_sepi_state(SepiState::Drafted);
        ctx.trace_push("after:alr_draft");
        push_fah(ctx, FahStage::Faha, &input.payload);

        Ok(AlrDraft {
            fan: input.fan,
            payload: input.payload,
            trace: ctx.trace.clone(),
        })
    }
}

impl Hookpoint<AlrDraft, Alr> for GateHp {
    fn id(&self) -> &'static str {
        "HP_GATE"
    }

    fn handle(&self, input: AlrDraft, ctx: &mut ExecutionContext) -> Result<Alr, HpError> {
        ctx.trace_push("gate:commit");
        push_fah(ctx, FahStage::Fahi, &input.payload);
        ctx.set_sepi_state(SepiState::Committed);
        ctx.set_sepi_anchor(*blake3::hash(&input.payload).as_bytes());

        let sepi_id = ctx.sepi.as_ref().map(|s| s.id).unwrap_or_default();

        Ok(Alr {
            fan: input.fan,
            payload: input.payload,
            sealed: true,
            anchored: true,
            sepi_id,
        })
    }
}

fn push_fah(ctx: &mut ExecutionContext, stage: FahStage, data: &[u8]) {
    let hash = *blake3::hash(data).as_bytes();
    ctx.fah_chain.push(FahRecord { stage, hash });
}

fn build_sepi_id(payload: &[u8], qpid: &str) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    let mut h = FNV_OFFSET;
    for b in qpid.as_bytes().iter().chain(payload.iter()) {
        h ^= *b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}
