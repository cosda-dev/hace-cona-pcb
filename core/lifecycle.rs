#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcbLifecycle {
    Registered,
    Ready,
    Serving,
}
