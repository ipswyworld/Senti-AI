// swarms/platform_swarm/src/security.rs
pub struct PlatformSecuritySwarm;
impl PlatformSecuritySwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Authentication Agent", "Authorization Agent", "Encryption Agent", "Secrets Agent", "Certificate Agent", "Key Management Agent", "Security Policy Agent"]
    }
}
