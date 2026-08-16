use alloc::vec::Vec;

pub type FanId = &'static str;
pub type HandlerFn = fn(Vec<u8>) -> Vec<u8>;

#[derive(Clone, Copy)]
pub struct Circuit {
    pub fan: FanId,
    pub handler: HandlerFn,
    pub power_limit: u32,
}

#[derive(Clone, Copy)]
pub struct Backbone {
    pcb_id: &'static str,
    circuits: &'static [Circuit],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcbError {
    FanNotFound,
}

impl Backbone {
    pub const fn new(pcb_id: &'static str, circuits: &'static [Circuit]) -> Self {
        Self { pcb_id, circuits }
    }

    pub fn route(&self, fan: &str, input: Vec<u8>) -> Result<Vec<u8>, PcbError> {
        for circuit in self.circuits {
            if circuit.fan == fan {
                return Ok((circuit.handler)(input));
            }
        }
        Err(PcbError::FanNotFound)
    }

    pub fn has_fan(&self, fan: &str) -> bool {
        self.circuits.iter().any(|c| c.fan == fan)
    }

    pub fn pcb_id(&self) -> &'static str {
        self.pcb_id
    }

    pub fn calculate_pcb_hash(&self) -> u64 {
        // Deterministic FNV-1a hash of (pcb_id + fan + handler ptr + power_limit)
        const FNV_OFFSET: u64 = 0xcbf29ce484222325;
        const FNV_PRIME: u64 = 0x100000001b3;

        let mut hash = FNV_OFFSET;
        for b in self.pcb_id.as_bytes() {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        for c in self.circuits {
            for b in c.fan.as_bytes() {
                hash ^= *b as u64;
                hash = hash.wrapping_mul(FNV_PRIME);
            }
            hash ^= c.handler as usize as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
            hash ^= c.power_limit as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash
    }
}
