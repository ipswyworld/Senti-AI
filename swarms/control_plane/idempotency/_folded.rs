// swarms/control_plane/idempotency/_folded.rs
//
// Layer 11 (task #152): fold-don't-delete note. Empty pre-scaffolded
// folder - real coverage already exists at: swarms/control_plane/src/consensus.rs (QuorumVoter::vote - proposal_id makes repeated votes idempotent)
// consensus.rs's own header comment names this folder (with ordering_guarantees/) as the real target for QuorumVoter.

pub const FOLDED_INTO: &str = "swarms/control_plane/src/consensus.rs (QuorumVoter::vote - proposal_id makes repeated votes idempotent)";
