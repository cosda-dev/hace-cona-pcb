use alloc::{collections::BTreeSet, string::String};

#[derive(Debug, Default)]
pub struct PcbRegistry {
    fans: BTreeSet<String>,
}

impl PcbRegistry {
    pub fn register(&mut self, fan: &str) {
        self.fans.insert(fan.to_string());
    }

    pub fn register_many(&mut self, fans: &[&str]) {
        for fan in fans {
            self.register(fan);
        }
    }

    pub fn contains(&self, fan: &str) -> bool {
        self.fans.contains(fan)
    }
}
