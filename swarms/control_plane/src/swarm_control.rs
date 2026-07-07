// swarms/control_plane/src/swarm_control.rs
// SwarmControl structure and SwarmController trait definitions

use uuid::Uuid;
use async_trait::async_trait;
use crate::errors::SwarmControlError;

pub struct SwarmControl {
    pub id:               Uuid,
    pub active_swarms:    usize,
    pub active_agents:    usize,
    pub queued_missions:  usize,
    pub running_missions: usize,
}

#[async_trait]
pub trait SwarmController {
    async fn initialize(&mut self) -> Result<(), SwarmControlError>;
    async fn receive_mission(&mut self) -> Result<(), SwarmControlError>;
    async fn validate_mission(&mut self) -> Result<(), SwarmControlError>;
    async fn build_swarm(&mut self) -> Result<(), SwarmControlError>;
    async fn assign_agents(&mut self) -> Result<(), SwarmControlError>;
    async fn launch_swarm(&mut self) -> Result<(), SwarmControlError>;
    async fn monitor_swarm(&mut self) -> Result<(), SwarmControlError>;
    async fn terminate_swarm(&mut self) -> Result<(), SwarmControlError>;
}

#[async_trait]
impl SwarmController for SwarmControl {
    async fn initialize(&mut self) -> Result<(), SwarmControlError> {
        Ok(())
    }
    async fn receive_mission(&mut self) -> Result<(), SwarmControlError> {
        self.queued_missions += 1;
        Ok(())
    }
    async fn validate_mission(&mut self) -> Result<(), SwarmControlError> {
        Ok(())
    }
    async fn build_swarm(&mut self) -> Result<(), SwarmControlError> {
        self.active_swarms += 1;
        Ok(())
    }
    async fn assign_agents(&mut self) -> Result<(), SwarmControlError> {
        self.active_agents += 3; // Assign mock swarm agents
        Ok(())
    }
    async fn launch_swarm(&mut self) -> Result<(), SwarmControlError> {
        if self.queued_missions > 0 {
            self.queued_missions -= 1;
        }
        self.running_missions += 1;
        Ok(())
    }
    async fn monitor_swarm(&mut self) -> Result<(), SwarmControlError> {
        Ok(())
    }
    async fn terminate_swarm(&mut self) -> Result<(), SwarmControlError> {
        if self.active_swarms > 0 {
            self.active_swarms -= 1;
        }
        if self.running_missions > 0 {
            self.running_missions -= 1;
        }
        Ok(())
    }
}

impl SwarmControl {
    pub fn new() -> Self {
        Self {
            id:               Uuid::new_v4(),
            active_swarms:    0,
            active_agents:    0,
            queued_missions:  0,
            running_missions: 0,
        }
    }
}
