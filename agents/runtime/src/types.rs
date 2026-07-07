// agents/runtime/src/types.rs
// RuntimeState enum definition matching runtime specs

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeState {
    Initializing,
    Running,
    Paused,
    Recovering,
    ShuttingDown,
    Offline,
}
