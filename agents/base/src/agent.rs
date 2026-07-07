// agents/base/src/agent.rs
// Core Agent trait specification

use async_trait::async_trait;

#[async_trait]
pub trait Agent {
    async fn initialize(&mut self);
    async fn start(&mut self);
    async fn stop(&mut self);
    async fn suspend(&mut self);
    async fn resume(&mut self);
    async fn execute(&mut self);
    async fn shutdown(&mut self);
}
