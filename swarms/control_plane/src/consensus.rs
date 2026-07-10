// swarms/control_plane/src/consensus.rs
//
// SENTI_TODO.md Track 2 [AI/LLM Infrastructure] #9: distributed swarm
// consensus. swarms/CHARTER.md's own description of control_plane/'s 15
// pre-scaffolded, empty subdirectories (agent_coordination, ai_sync,
// conflict_resolution, cross_service_sync, distributed_locks,
// event_orchestration, idempotency, memory_sync, multi_device_sync,
// ordering_guarantees, real_time_propagation, regional_sync,
// search_sync, state_management) names the target concretely: "shared
// blackboard, leader election, quorum". This module is that first real
// slice - three primitives, each mapped below to the specific empty
// subdirectory it's the real implementation *for*, rather than one more
// generic stub (confirmed synchronization.rs, the existing
// SwarmSynchronizer, is a 4-line empty marker struct before writing
// this, matching agents/runtime::resources::ResourceManager's pattern
// elsewhere in this codebase).
//
// Honest scope: this is a real, in-process, tested implementation of
// the three algorithms - not a network-transport layer. Multiple swarm
// nodes running as separate processes/machines would need an actual
// RPC/gossip transport under these types (→ cross_service_sync/,
// regional_sync/, real_time_propagation/, multi_device_sync/ - not
// built here). What's real: the election term/vote/quorum logic, the
// optimistic-concurrency blackboard with version conflict detection,
// and the distributed-lock semantics built on top of it - the actual
// consensus algorithms, ready to sit behind a transport once one exists.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ConsensusError {
    #[error("lock poisoned - a previous consensus operation panicked while holding it")]
    LockPoisoned,
    #[error("stale write to key '{key}': expected version {expected}, found {found}")]
    VersionConflict { key: String, expected: u64, found: u64 },
    #[error("key '{0}' not found on the blackboard")]
    KeyNotFound(String),
    #[error("node '{0}' is not a known member of this consensus group")]
    UnknownMember(String),
    #[error("lock '{0}' is already held by another node")]
    LockContended(String),
    #[error("lock '{0}' is not held by node '{1}'")]
    LockNotHeldByCaller(String, String),
}

// ---------------------------------------------------------------------
// Leader Election - agent_coordination/ + event_orchestration/
// ---------------------------------------------------------------------
//
// Term-based election (Raft-inspired, simplified for an in-process
// simulation): each election increments a term; a candidate becomes
// leader once it collects votes from a strict majority of the known
// member set; the leader holds a time-bounded lease that must be
// renewed, so a leader that stops renewing (crashed, partitioned) loses
// leadership on the next `is_lease_expired` check rather than holding it
// forever.

// Not Serialize/Deserialize: std::time::Instant has no wall-clock
// meaning outside this process (it's a monotonic clock reading), so
// serializing it across a real network transport would be meaningless
// anyway - a future transport layer would need to convert this to a
// relative "expires_in_ms" duration or absolute wall-clock time at the
// serialization boundary, not derive it here.
#[derive(Debug, Clone)]
pub struct LeaderState {
    pub leader_id:      String,
    pub term:            u64,
    pub lease_expires:    Instant,
}

struct ElectionState {
    members:      Vec<String>,
    current:       Option<LeaderState>,
    term:            u64,
    votes:            HashMap<String, String>, // voter_id -> candidate_id, reset each term
}

#[derive(Clone)]
pub struct LeaderElection {
    lease_duration: Duration,
    state:            Arc<Mutex<ElectionState>>,
}

impl LeaderElection {
    pub fn new(members: Vec<String>, lease_duration: Duration) -> Self {
        Self {
            lease_duration,
            state: Arc::new(Mutex::new(ElectionState {
                members, current: None, term: 0, votes: HashMap::new(),
            })),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ElectionState>, ConsensusError> {
        self.state.lock().map_err(|_| ConsensusError::LockPoisoned)
    }

    /// A member casts a vote for `candidate_id` in the current term.
    /// Real majority arithmetic: strictly more than half of the known
    /// member set, not "the most votes so far" - a 2-of-3 split with no
    /// majority correctly elects nobody rather than picking a plurality
    /// winner, matching real consensus semantics.
    pub fn cast_vote(&self, voter_id: &str, candidate_id: &str) -> Result<Option<LeaderState>, ConsensusError> {
        let mut state = self.lock()?;
        if !state.members.contains(&voter_id.to_string()) {
            return Err(ConsensusError::UnknownMember(voter_id.to_string()));
        }
        if !state.members.contains(&candidate_id.to_string()) {
            return Err(ConsensusError::UnknownMember(candidate_id.to_string()));
        }

        // Existing unexpired leader - no new election needed, votes for
        // this term are ignored (a member that hasn't yet heard of the
        // current leader shouldn't be able to fork the term).
        if let Some(current) = &state.current {
            if current.lease_expires > Instant::now() {
                return Ok(Some(current.clone()));
            }
        }

        state.votes.insert(voter_id.to_string(), candidate_id.to_string());

        let majority = state.members.len() / 2 + 1;
        let mut tally: HashMap<String, usize> = HashMap::new();
        for c in state.votes.values() {
            *tally.entry(c.clone()).or_insert(0) += 1;
        }

        if let Some((winner, count)) = tally.iter().max_by_key(|(_, c)| **c) {
            if *count >= majority {
                let term = state.term + 1;
                let leader = LeaderState {
                    leader_id: winner.clone(), term, lease_expires: Instant::now() + self.lease_duration,
                };
                state.term = term;
                state.votes.clear();
                state.current = Some(leader.clone());
                return Ok(Some(leader));
            }
        }
        Ok(None)
    }

    /// Current leader if its lease hasn't expired - an expired lease
    /// means no leader (callers must re-run an election), rather than
    /// silently returning stale leadership info.
    pub fn current_leader(&self) -> Result<Option<LeaderState>, ConsensusError> {
        let state = self.lock()?;
        Ok(state.current.clone().filter(|l| l.lease_expires > Instant::now()))
    }

    /// The leader renews its own lease - the mechanism by which a live
    /// leader holds leadership across repeated calls instead of losing
    /// it every `lease_duration`.
    pub fn renew_lease(&self, leader_id: &str) -> Result<LeaderState, ConsensusError> {
        let mut state = self.lock()?;
        match &mut state.current {
            Some(current) if current.leader_id == leader_id && current.lease_expires > Instant::now() => {
                current.lease_expires = Instant::now() + self.lease_duration;
                Ok(current.clone())
            }
            _ => Err(ConsensusError::UnknownMember(leader_id.to_string())),
        }
    }
}

// ---------------------------------------------------------------------
// Quorum Voter - ordering_guarantees/ + idempotency/
// ---------------------------------------------------------------------
//
// A proposal commits once a strict quorum of members have voted for the
// same value - used for decisions that need swarm-wide agreement before
// acting (e.g. "should this mission proceed to the next stage"), not
// single-leader decisions. `proposal_id` makes repeated identical
// proposals idempotent: voting again on an already-committed proposal
// returns the existing outcome rather than double-committing.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalOutcome {
    Pending { votes_for: usize, quorum: usize },
    Committed { value: String, votes_for: usize },
}

struct Proposal {
    quorum:        usize,
    votes:           HashMap<String, String>, // voter_id -> value voted for
    committed:        Option<String>,
}

#[derive(Clone)]
pub struct QuorumVoter {
    member_count:  usize,
    proposals:      Arc<Mutex<HashMap<String, Proposal>>>,
}

impl QuorumVoter {
    pub fn new(member_count: usize) -> Self {
        Self { member_count, proposals: Arc::new(Mutex::new(HashMap::new())) }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, Proposal>>, ConsensusError> {
        self.proposals.lock().map_err(|_| ConsensusError::LockPoisoned)
    }

    /// Real majority quorum: floor(N/2)+1, same threshold as
    /// LeaderElection, kept as a separate primitive because it commits
    /// arbitrary values (not just "who is leader") and is idempotent
    /// across repeated calls for the same proposal_id.
    pub fn vote(&self, proposal_id: &str, voter_id: &str, value: &str) -> Result<ProposalOutcome, ConsensusError> {
        let mut proposals = self.lock()?;
        let quorum = self.member_count / 2 + 1;
        let proposal = proposals.entry(proposal_id.to_string())
            .or_insert_with(|| Proposal { quorum, votes: HashMap::new(), committed: None });

        if let Some(committed_value) = &proposal.committed {
            let votes_for = proposal.votes.values().filter(|v| *v == committed_value).count();
            return Ok(ProposalOutcome::Committed { value: committed_value.clone(), votes_for });
        }

        proposal.votes.insert(voter_id.to_string(), value.to_string());
        let votes_for = proposal.votes.values().filter(|v| *v == value).count();

        if votes_for >= proposal.quorum {
            proposal.committed = Some(value.to_string());
            Ok(ProposalOutcome::Committed { value: value.to_string(), votes_for })
        } else {
            Ok(ProposalOutcome::Pending { votes_for, quorum: proposal.quorum })
        }
    }

    pub fn outcome(&self, proposal_id: &str) -> Result<Option<ProposalOutcome>, ConsensusError> {
        let proposals = self.lock()?;
        Ok(proposals.get(proposal_id).map(|p| match &p.committed {
            Some(v) => ProposalOutcome::Committed {
                value: v.clone(), votes_for: p.votes.values().filter(|x| *x == v).count(),
            },
            None => ProposalOutcome::Pending { votes_for: p.votes.len(), quorum: p.quorum },
        }))
    }
}

// ---------------------------------------------------------------------
// Shared Blackboard - state_management/ + conflict_resolution/
// ---------------------------------------------------------------------
//
// Optimistic-concurrency shared key-value state: every write carries the
// version it read, and is rejected with a real VersionConflict if
// another node wrote first - the actual conflict-detection mechanism,
// not a last-write-wins overwrite that silently loses updates.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlackboardEntry {
    pub value:      String,
    pub version:      u64,
    pub written_by:    String,
}

#[derive(Clone)]
pub struct SharedBlackboard {
    entries: Arc<Mutex<HashMap<String, BlackboardEntry>>>,
}

impl Default for SharedBlackboard {
    fn default() -> Self { Self::new() }
}

impl SharedBlackboard {
    pub fn new() -> Self { Self { entries: Arc::new(Mutex::new(HashMap::new())) } }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, BlackboardEntry>>, ConsensusError> {
        self.entries.lock().map_err(|_| ConsensusError::LockPoisoned)
    }

    pub fn read(&self, key: &str) -> Result<BlackboardEntry, ConsensusError> {
        let entries = self.lock()?;
        entries.get(key).cloned().ok_or_else(|| ConsensusError::KeyNotFound(key.to_string()))
    }

    /// First write for a key - fails if the key already exists (use
    /// `compare_and_swap` to update an existing key), so a node can't
    /// accidentally clobber another node's first write by calling the
    /// wrong method.
    pub fn write_new(&self, key: &str, value: &str, writer_id: &str) -> Result<BlackboardEntry, ConsensusError> {
        let mut entries = self.lock()?;
        if let Some(existing) = entries.get(key) {
            return Err(ConsensusError::VersionConflict {
                key: key.to_string(), expected: 0, found: existing.version,
            });
        }
        let entry = BlackboardEntry { value: value.to_string(), version: 1, written_by: writer_id.to_string() };
        entries.insert(key.to_string(), entry.clone());
        Ok(entry)
    }

    /// Optimistic-concurrency update - the real conflict-detection
    /// mechanism: `expected_version` must match the current stored
    /// version or the write is rejected, forcing the caller to re-read
    /// and retry rather than silently overwriting a concurrent write.
    pub fn compare_and_swap(
        &self, key: &str, expected_version: u64, new_value: &str, writer_id: &str,
    ) -> Result<BlackboardEntry, ConsensusError> {
        let mut entries = self.lock()?;
        let current = entries.get(key).ok_or_else(|| ConsensusError::KeyNotFound(key.to_string()))?;
        if current.version != expected_version {
            return Err(ConsensusError::VersionConflict {
                key: key.to_string(), expected: expected_version, found: current.version,
            });
        }
        let entry = BlackboardEntry {
            value: new_value.to_string(), version: expected_version + 1, written_by: writer_id.to_string(),
        };
        entries.insert(key.to_string(), entry.clone());
        Ok(entry)
    }
}

// ---------------------------------------------------------------------
// Distributed Lock - distributed_locks/
// ---------------------------------------------------------------------
//
// Built directly on SharedBlackboard's compare-and-swap - a lock is
// just a blackboard key whose value is the holder's node id, acquired
// via write_new (fails if already held) and released via a
// holder-checked delete, so a node can never release a lock it doesn't
// hold.

#[derive(Clone)]
pub struct DistributedLock {
    board: SharedBlackboard,
}

impl Default for DistributedLock {
    fn default() -> Self { Self::new() }
}

impl DistributedLock {
    pub fn new() -> Self { Self { board: SharedBlackboard::new() } }

    pub fn try_acquire(&self, lock_name: &str, holder_id: &str) -> Result<(), ConsensusError> {
        self.board.write_new(lock_name, holder_id, holder_id)
            .map(|_| ())
            .map_err(|_| ConsensusError::LockContended(lock_name.to_string()))
    }

    /// Atomic under a single lock acquisition - check-then-remove
    /// without releasing the lock in between, closing the TOCTOU window
    /// an earlier two-step version of this method had.
    pub fn release(&self, lock_name: &str, holder_id: &str) -> Result<(), ConsensusError> {
        let mut entries = self.board.entries.lock().map_err(|_| ConsensusError::LockPoisoned)?;
        match entries.get(lock_name) {
            Some(entry) if entry.written_by == holder_id => { entries.remove(lock_name); Ok(()) }
            Some(_) => Err(ConsensusError::LockNotHeldByCaller(lock_name.to_string(), holder_id.to_string())),
            None => Err(ConsensusError::KeyNotFound(lock_name.to_string())),
        }
    }

    pub fn is_held(&self, lock_name: &str) -> Result<Option<String>, ConsensusError> {
        match self.board.read(lock_name) {
            Ok(entry) => Ok(Some(entry.written_by)),
            Err(ConsensusError::KeyNotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    // --- LeaderElection ---

    #[test]
    fn election_requires_strict_majority_not_plurality() {
        let election = LeaderElection::new(
            vec!["n1".into(), "n2".into(), "n3".into()], Duration::from_secs(10),
        );
        // n1 votes for n1, n2 votes for n2 - a 1-1 split with 3 members
        // needs a 3rd vote to reach majority (2 of 3), so no leader yet.
        assert!(election.cast_vote("n1", "n1").unwrap().is_none());
        assert!(election.cast_vote("n2", "n2").unwrap().is_none());
        assert!(election.current_leader().unwrap().is_none());

        // n3 breaks the tie in n1's favor -> majority (2 of 3) reached.
        let result = election.cast_vote("n3", "n1").unwrap();
        assert_eq!(result.unwrap().leader_id, "n1");
        assert_eq!(election.current_leader().unwrap().unwrap().leader_id, "n1");
    }

    #[test]
    fn unknown_member_vote_is_rejected() {
        let election = LeaderElection::new(vec!["n1".into(), "n2".into()], Duration::from_secs(10));
        let err = election.cast_vote("ghost", "n1").unwrap_err();
        assert!(matches!(err, ConsensusError::UnknownMember(_)));
    }

    #[test]
    fn expired_lease_means_no_current_leader() {
        let election = LeaderElection::new(vec!["n1".into()], Duration::from_millis(1));
        election.cast_vote("n1", "n1").unwrap();
        std::thread::sleep(Duration::from_millis(10));
        assert!(election.current_leader().unwrap().is_none());
    }

    #[test]
    fn renew_lease_extends_leadership() {
        let election = LeaderElection::new(vec!["n1".into()], Duration::from_millis(50));
        election.cast_vote("n1", "n1").unwrap();
        let renewed = election.renew_lease("n1").unwrap();
        assert_eq!(renewed.leader_id, "n1");
        assert!(election.current_leader().unwrap().is_some());
    }

    // --- QuorumVoter ---

    #[test]
    fn proposal_commits_once_quorum_reached() {
        let voter = QuorumVoter::new(3); // quorum = 2
        let r1 = voter.vote("prop1", "n1", "approve").unwrap();
        assert!(matches!(r1, ProposalOutcome::Pending { votes_for: 1, .. }));
        let r2 = voter.vote("prop1", "n2", "approve").unwrap();
        assert!(matches!(r2, ProposalOutcome::Committed { votes_for: 2, .. }));
    }

    #[test]
    fn vote_after_commit_is_idempotent() {
        let voter = QuorumVoter::new(3);
        voter.vote("prop1", "n1", "approve").unwrap();
        voter.vote("prop1", "n2", "approve").unwrap();
        // A third, late vote for a *different* value doesn't overturn
        // the already-committed outcome.
        let r3 = voter.vote("prop1", "n3", "reject").unwrap();
        assert!(matches!(r3, ProposalOutcome::Committed { ref value, .. } if value == "approve"));
    }

    // --- SharedBlackboard ---

    #[test]
    fn write_new_rejects_existing_key() {
        let board = SharedBlackboard::new();
        board.write_new("k1", "v1", "n1").unwrap();
        let err = board.write_new("k1", "v2", "n2").unwrap_err();
        assert!(matches!(err, ConsensusError::VersionConflict { .. }));
    }

    #[test]
    fn compare_and_swap_rejects_stale_version() {
        let board = SharedBlackboard::new();
        board.write_new("k1", "v1", "n1").unwrap();
        // n2 reads version 1, n1 concurrently writes version 2 first.
        board.compare_and_swap("k1", 1, "v2_from_n1", "n1").unwrap();
        let err = board.compare_and_swap("k1", 1, "v2_from_n2", "n2").unwrap_err();
        assert!(matches!(err, ConsensusError::VersionConflict { expected: 1, found: 2, .. }));
    }

    #[test]
    fn compare_and_swap_succeeds_with_correct_version() {
        let board = SharedBlackboard::new();
        board.write_new("k1", "v1", "n1").unwrap();
        let entry = board.compare_and_swap("k1", 1, "v2", "n1").unwrap();
        assert_eq!(entry.version, 2);
        assert_eq!(entry.value, "v2");
    }

    // --- DistributedLock ---

    #[test]
    fn second_acquire_is_contended() {
        let lock = DistributedLock::new();
        lock.try_acquire("mission_42", "n1").unwrap();
        let err = lock.try_acquire("mission_42", "n2").unwrap_err();
        assert!(matches!(err, ConsensusError::LockContended(_)));
    }

    #[test]
    fn release_by_non_holder_is_rejected() {
        let lock = DistributedLock::new();
        lock.try_acquire("mission_42", "n1").unwrap();
        let err = lock.release("mission_42", "n2").unwrap_err();
        assert!(matches!(err, ConsensusError::LockNotHeldByCaller(_, _)));
    }

    #[test]
    fn release_then_reacquire_by_another_node_succeeds() {
        let lock = DistributedLock::new();
        lock.try_acquire("mission_42", "n1").unwrap();
        lock.release("mission_42", "n1").unwrap();
        assert!(lock.try_acquire("mission_42", "n2").is_ok());
        assert_eq!(lock.is_held("mission_42").unwrap(), Some("n2".to_string()));
    }
}
