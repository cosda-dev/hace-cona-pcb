use super::{context::ExecutionContext, types::HpError};

pub trait Hookpoint<I, O>: Send + Sync {
    fn id(&self) -> &'static str;

    fn pre_check(&self, _input: &I, _ctx: &ExecutionContext) -> Result<(), HpError> {
        Ok(())
    }

    fn handle(&self, input: I, ctx: &mut ExecutionContext) -> Result<O, HpError>;

    fn post_check(&self, _output: &O, _ctx: &ExecutionContext) -> Result<(), HpError> {
        Ok(())
    }

    fn run(&self, input: I, ctx: &mut ExecutionContext) -> Result<O, HpError> {
        self.pre_check(&input, ctx)?;
        let out = self.handle(input, ctx)?;
        self.post_check(&out, ctx)?;
        Ok(out)
    }
}
