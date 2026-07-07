// swarms/missions/src/validator.rs
// MissionValidator definition

pub struct MissionValidator;

impl MissionValidator {
    pub fn validate_request(&self, request: &str) -> bool {
        !request.is_empty()
    }
}
