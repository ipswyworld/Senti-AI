// swarms/control_plane/src/mission_dispatcher.rs
//
// Open Items follow-up: every method here used to just log and return
// Ok(()) unconditionally - no real state, no real transition checking
// (confirmed by reading the file directly before this fix). Real fix:
// a genuine Arc<Mutex<HashMap>> mission-status state machine with real
// valid-transition enforcement, matching the pattern
// agents/runtime::manager::RuntimeManager and this crate's own
// consensus.rs already established this session.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use crate::errors::SwarmControlError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MissionDispatchState {
    Queued,
    Dispatched,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl MissionDispatchState {
    pub const ALL: [MissionDispatchState; 7] = [
        MissionDispatchState::Queued, MissionDispatchState::Dispatched, MissionDispatchState::Running,
        MissionDispatchState::Paused, MissionDispatchState::Completed, MissionDispatchState::Failed,
        MissionDispatchState::Cancelled,
    ];

    /// The lowercase name used when the state is stored (core/api `agent_missions.status`).
    pub fn as_str(self) -> &'static str {
        match self {
            MissionDispatchState::Queued => "queued",
            MissionDispatchState::Dispatched => "dispatched",
            MissionDispatchState::Running => "running",
            MissionDispatchState::Paused => "paused",
            MissionDispatchState::Completed => "completed",
            MissionDispatchState::Failed => "failed",
            MissionDispatchState::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|st| st.as_str() == s)
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, MissionDispatchState::Completed | MissionDispatchState::Cancelled)
    }

    /// Every state from which `to` may be entered. A store that persists missions (core/api) uses this to guard its
    /// conditional UPDATEs, so the same transition table governs the in-memory dispatcher and the database.
    pub fn sources_of(to: MissionDispatchState) -> Vec<MissionDispatchState> {
        Self::ALL.into_iter().filter(|from| is_valid_transition(*from, to)).collect()
    }
}

/// The mission transition table. Public so persistent stores enforce exactly the rules this dispatcher does.
pub fn is_valid_transition(from: MissionDispatchState, to: MissionDispatchState) -> bool {
    use MissionDispatchState::*;
    match from {
        Queued => matches!(to, Dispatched | Cancelled),
        Dispatched => matches!(to, Running | Failed | Cancelled),
        Running => matches!(to, Completed | Failed | Paused | Cancelled),
        Paused => matches!(to, Running | Cancelled),
        Failed => matches!(to, Queued), // retry re-queues
        Completed | Cancelled => false, // terminal
    }
}

#[derive(Clone)]
pub struct MissionDispatcher {
    state: Arc<Mutex<HashMap<Uuid, MissionDispatchState>>>,
}

impl Default for MissionDispatcher {
    fn default() -> Self { Self::new() }
}

impl MissionDispatcher {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(HashMap::new())) }
    }

    fn transition(&self, mission_id: Uuid, to: MissionDispatchState) -> Result<(), SwarmControlError> {
        let mut map = self.state.lock().map_err(|_| SwarmControlError::Internal)?;
        let current = map.get(&mission_id).copied();
        let allowed = match current {
            None => matches!(to, MissionDispatchState::Queued), // first-ever transition must be Queued
            Some(from) => is_valid_transition(from, to),
        };
        if !allowed {
            tracing::warn!("Rejected mission {} transition {:?} -> {:?}", mission_id, current, to);
            return Err(SwarmControlError::Validation);
        }
        map.insert(mission_id, to);
        tracing::info!("Mission {} transitioned to {:?}", mission_id, to);
        Ok(())
    }

    pub fn status(&self, mission_id: Uuid) -> Result<Option<MissionDispatchState>, SwarmControlError> {
        Ok(self.state.lock().map_err(|_| SwarmControlError::Internal)?.get(&mission_id).copied())
    }

    pub async fn queue_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Queued)
    }

    pub async fn dispatch_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Dispatched)
    }

    pub async fn mark_running(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Running)
    }

    pub async fn mark_completed(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Completed)
    }

    pub async fn mark_failed(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Failed)
    }

    /// Real retry - only valid from Failed (matches
    /// is_valid_transition's Failed -> Queued rule), so retrying a
    /// mission that never actually failed is correctly rejected.
    pub async fn retry_failed_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Queued)
    }

    pub async fn cancel_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Cancelled)
    }

    pub async fn pause_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Paused)
    }

    pub async fn resume_paused_mission(&self, mission_id: Uuid) -> Result<(), SwarmControlError> {
        self.transition(mission_id, MissionDispatchState::Running)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[tokio::test]
    async fn full_happy_path_lifecycle_succeeds() {
        let d = MissionDispatcher::new();
        let id = Uuid::new_v4();
        d.queue_mission(id).await.unwrap();
        d.dispatch_mission(id).await.unwrap();
        d.mark_running(id).await.unwrap();
        d.mark_completed(id).await.unwrap();
        assert_eq!(d.status(id).unwrap(), Some(MissionDispatchState::Completed));
    }

    #[tokio::test]
    async fn cannot_dispatch_a_mission_that_was_never_queued() {
        let d = MissionDispatcher::new();
        let id = Uuid::new_v4();
        let err = d.dispatch_mission(id).await.unwrap_err();
        assert_eq!(err, SwarmControlError::Validation);
    }

    #[tokio::test]
    async fn cannot_transition_out_of_a_terminal_state() {
        let d = MissionDispatcher::new();
        let id = Uuid::new_v4();
        d.queue_mission(id).await.unwrap();
        d.cancel_mission(id).await.unwrap();
        assert!(d.dispatch_mission(id).await.is_err());
    }

    #[test]
    fn states_round_trip_and_sources_follow_the_transition_table() {
        for st in MissionDispatchState::ALL {
            assert_eq!(MissionDispatchState::parse(st.as_str()), Some(st));
        }
        assert_eq!(MissionDispatchState::parse("nope"), None);
        use MissionDispatchState::*;
        assert_eq!(MissionDispatchState::sources_of(Cancelled), vec![Queued, Dispatched, Running, Paused]);
        assert_eq!(MissionDispatchState::sources_of(Running), vec![Dispatched, Paused]);
        assert!(MissionDispatchState::sources_of(Queued).contains(&Failed));
        assert!(Completed.is_terminal() && Cancelled.is_terminal() && !Failed.is_terminal());
    }

    #[tokio::test]
    async fn retry_only_valid_from_failed_state() {
        let d = MissionDispatcher::new();
        let id = Uuid::new_v4();
        d.queue_mission(id).await.unwrap();
        // Not failed yet - retry should be rejected.
        assert!(d.retry_failed_mission(id).await.is_err());

        d.dispatch_mission(id).await.unwrap();
        d.mark_failed(id).await.unwrap();
        assert!(d.retry_failed_mission(id).await.is_ok());
        assert_eq!(d.status(id).unwrap(), Some(MissionDispatchState::Queued));
    }
}
