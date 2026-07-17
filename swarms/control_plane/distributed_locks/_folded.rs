// swarms/control_plane/distributed_locks/_folded.rs
//
// Layer 11 (task #152): fold-don't-delete note. Empty pre-scaffolded
// folder - real coverage already exists at: swarms/control_plane/src/consensus.rs (DistributedLock, built on SharedBlackboard::write_new/compare_and_swap)
// consensus.rs's own header comment names this folder as the real target for DistributedLock. Honest scope: in-process only, not a cross-machine transport (see gap note below for the transport-dependent folders).

pub const FOLDED_INTO: &str = "swarms/control_plane/src/consensus.rs (DistributedLock, built on SharedBlackboard::write_new/compare_and_swap)";
