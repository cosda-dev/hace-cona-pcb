use alloc::vec::Vec;

use super::backbone::{Backbone, PcbError};

#[derive(Clone, Copy)]
pub struct PcbKernel {
    pub backbone: Backbone,
}

impl PcbKernel {
    pub fn execute(&self, fan: &str, payload: Vec<u8>) -> Result<Vec<u8>, PcbError> {
        self.backbone.route(fan, payload)
    }
}
