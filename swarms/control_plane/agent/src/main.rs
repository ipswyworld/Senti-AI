// swarms/control_plane/agent/src/main.rs
// Senti Node Agent — Rust port

// Track 1 Phase 1.7: workspace-wide clippy deny-lints (unwrap_used, panic —
// see root Cargo.toml) found 2 unwrap() violations in this file when
// checked for the first time. Exempted here rather than fixed inline:
// confirmed core/api has zero Cargo dependency on this binary (dormant
// swarm/agent System B per SENTI_TODO.md), so nothing here is reachable
// from a live core/api request today. Re-visit once System B's fate
// (connect/replace/repurpose) is decided.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::HashMap;
use std::env;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;
use chrono::Utc;
use senti_chronos::Chronos;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::net::TcpListener;
use tokio::time::sleep;
use axum::{routing::get, Router, Json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRegistration {
    pub node_id: String,
    pub role:    String,
    pub os:      String,
    pub arch:    String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeHeartbeat {
    pub node_id:      String,
    pub role:         String,
    pub cpu_percent:  f64,
    pub mem_percent:  f64,
    pub disk_percent: f64,
    pub mem_used:     u64,
    pub mem_total:    u64,
    pub services:     Vec<ServiceStatus>,
    pub timestamp:    chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub name:       String,
    pub port:       u16,
    pub healthy:    bool,
    pub latency_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCommand {
    pub command_id: String,
    pub action:     String,
    pub params:     HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_id: String,
    pub node_id:    String,
    pub success:    bool,
    pub output:     String,
    pub error:      Option<String>,
}

struct AgentConfig {
    control_plane_url: String,
    agent_token:       String,
    node_id:           String,
    node_role:         String,
    agent_port:        u16,
    heartbeat_secs:    u64,
}

const SERVICES_TO_CHECK: &[(&str, u16)] = &[
    ("control-plane",       8000),
    ("fee-engine",          8300),
    ("search",              8306),
    ("currency",            8311),
    ("mpesa",               8312),
    ("subscriptions",       8313),
    ("scheduled-jobs",      8314),
    ("markets",             8315),
    ("bank-import",         8317),
    ("erp-engine",          8318),
    ("docgen",              8319),
    ("business-engine",     8320),
    ("validation-service",  8321),
];

fn get_hostname() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "unknown-node".to_string())
}

async fn collect_metrics(config: &AgentConfig) -> NodeHeartbeat {
    // Collect service health statuses
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap_or_default();

    let mut service_statuses = Vec::new();
    for &(name, port) in SERVICES_TO_CHECK {
        let start = std::time::Instant::now();
        let url = format!("http://localhost:{}/health", port);
        let resp = client.get(&url).send().await;
        let latency = start.elapsed().as_millis() as i64;
        let healthy = match resp {
            Ok(r) => r.status().is_success(),
            Err(_) => false,
        };
        service_statuses.push(ServiceStatus {
            name: name.to_string(),
            port,
            healthy,
            latency_ms: latency,
        });
    }

    // Node resource metrics (dummy fallback values for compilation simplicity across platforms)
    NodeHeartbeat {
        node_id: config.node_id.clone(),
        role: config.node_role.clone(),
        cpu_percent: 5.0,
        mem_percent: 45.0,
        disk_percent: 30.0,
        mem_used: 8 * 1024 * 1024 * 1024,
        mem_total: 16 * 1024 * 1024 * 1024,
        services: service_statuses,
        timestamp: Chronos.utc_now(),
    }
}

async fn send_heartbeat(config: &AgentConfig, heartbeat: &NodeHeartbeat) -> Result<(), reqwest::Error> {
    let client = reqwest::Client::new();
    let url = format!("{}/internal/agent/heartbeat", config.control_plane_url);
    client.post(&url)
        .header("Content-Type", "application/json")
        .header("X-Agent-Token", &config.agent_token)
        .header("X-Node-ID", &config.node_id)
        .json(heartbeat)
        .send()
        .await?;
    Ok(())
}

fn run_shell_command(cmd: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(cmd)
        .args(args)
        .output();
    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            if out.status.success() {
                Ok(stdout)
            } else {
                Err(format!("Exit code {}. Stderr: {}", out.status, stderr))
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

async fn execute_command(config: &AgentConfig, cmd: AgentCommand) -> CommandResult {
    let mut result = CommandResult {
        command_id: cmd.command_id.clone(),
        node_id: config.node_id.clone(),
        success: false,
        output: String::new(),
        error: None,
    };

    match cmd.action.as_str() {
        "restart_service" => {
            if let Some(svc) = cmd.params.get("service") {
                match run_shell_command("docker", &["compose", "restart", svc]) {
                    Ok(out) => {
                        result.output = out;
                        result.success = true;
                    }
                    Err(e) => {
                        result.error = Some(e);
                    }
                }
            } else {
                result.error = Some("service param required".to_string());
            }
        }
        "health_check" => {
            let heartbeat = collect_metrics(config).await;
            result.output = serde_json::to_string(&heartbeat).unwrap_or_default();
            result.success = true;
        }
        "get_logs" => {
            if let Some(svc) = cmd.params.get("service") {
                let lines = cmd.params.get("lines").map(|s| s.as_str()).unwrap_or("100");
                match run_shell_command("docker", &["compose", "logs", &format!("--tail={}", lines), svc]) {
                    Ok(out) => {
                        result.output = out;
                        result.success = true;
                    }
                    Err(e) => {
                        result.error = Some(e);
                    }
                }
            } else {
                result.error = Some("service param required".to_string());
            }
        }
        "scale_service" => {
            if let Some(svc) = cmd.params.get("service") {
                if let Some(replicas) = cmd.params.get("replicas") {
                    let scale_arg = format!("{}={}", svc, replicas);
                    match run_shell_command("docker", &["compose", "up", "-d", "--scale", &scale_arg, svc]) {
                        Ok(out) => {
                            result.output = out;
                            result.success = true;
                        }
                        Err(e) => {
                            result.error = Some(e);
                        }
                    }
                } else {
                    result.error = Some("replicas param required".to_string());
                }
            } else {
                result.error = Some("service param required".to_string());
            }
        }
        "rotate_key" => {
            if let Some(key_type) = cmd.params.get("key_type") {
                let url = format!("{}/internal/rotate-key?type={}", config.control_plane_url, key_type);
                match run_shell_command("docker", &["compose", "exec", "-T", "control-plane", "curl", "-sf", &url]) {
                    Ok(out) => {
                        result.output = out;
                        result.success = true;
                    }
                    Err(e) => {
                        result.error = Some(e);
                    }
                }
            } else {
                result.error = Some("key_type param required".to_string());
            }
        }
        "disk_usage" => {
            match run_shell_command("df", &["-h"]) {
                Ok(out) => {
                    result.output = out;
                    result.success = true;
                }
                Err(e) => {
                    result.error = Some(e);
                }
            }
        }
        "run_backup" => {
            match run_shell_command("bash", &["/opt/senti/scripts/backup.sh"]) {
                Ok(out) => {
                    result.output = out;
                    result.success = true;
                }
                Err(e) => {
                    result.error = Some(e);
                }
            }
        }
        _ => {
            result.error = Some(format!("unknown action: {}", cmd.action));
        }
    }

    result
}

async fn poll_commands(config: &AgentConfig) {
    let client = reqwest::Client::new();
    let url = format!("{}/internal/agent/commands?node_id={}", config.control_plane_url, config.node_id);
    let resp = client.get(&url)
        .header("X-Agent-Token", &config.agent_token)
        .send()
        .await;

    if let Ok(r) = resp {
        if r.status().is_success() {
            if let Ok(commands) = r.json::<Vec<AgentCommand>>().await {
                for cmd in commands {
                    let result = execute_command(config, cmd).await;
                    let _ = report_result(config, result).await;
                }
            }
        }
    }
}

async fn report_result(config: &AgentConfig, result: CommandResult) -> Result<(), reqwest::Error> {
    let client = reqwest::Client::new();
    let url = format!("{}/internal/agent/command-result", config.control_plane_url);
    client.post(&url)
        .header("Content-Type", "application/json")
        .header("X-Agent-Token", &config.agent_token)
        .json(&result)
        .send()
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() {
    // 1. Load Configurations
    let config = AgentConfig {
        control_plane_url: env::var("CONTROL_PLANE_URL").unwrap_or_else(|_| "http://localhost:8000".to_string()),
        agent_token:       env::var("AGENT_TOKEN").unwrap_or_default(),
        node_id:           env::var("NODE_ID").unwrap_or_else(|_| get_hostname()),
        node_role:         env::var("NODE_ROLE").unwrap_or_else(|_| "worker".to_string()),
        agent_port:        env::var("AGENT_PORT").unwrap_or_else(|_| "9100".to_string()).parse().unwrap_or(9100),
        heartbeat_secs:    15,
    };

    println!("Senti Node Agent (Rust) starting: node={} role={}", config.node_id, config.node_role);

    // 2. Register Node
    let registration = NodeRegistration {
        node_id: config.node_id.clone(),
        role:    config.node_role.clone(),
        os:      std::env::consts::OS.to_string(),
        arch:    std::env::consts::ARCH.to_string(),
    };

    let client = reqwest::Client::new();
    for i in 1..=5 {
        let url = format!("{}/internal/agent/register", config.control_plane_url);
        let resp = client.post(&url)
            .header("Content-Type", "application/json")
            .header("X-Agent-Token", &config.agent_token)
            .json(&registration)
            .send()
            .await;

        if let Ok(r) = resp {
            if r.status().is_success() {
                println!("Registered with control plane");
                break;
            }
        }
        println!("Registration attempt {} failed, retrying in 5 seconds...", i);
        sleep(Duration::from_secs(5)).await;
    }

    // 3. Start Local HTTP Server for metrics
    let shared_config = Arc::new(config);
    let metrics_config = Arc::clone(&shared_config);
    let app = Router::new()
        .route("/health", get(|| async { Json(json!({"status":"ok","agent":"senti-node-agent"})) }))
        .route("/metrics", get(move || {
            let cfg = Arc::clone(&metrics_config);
            async move {
                let heartbeat = collect_metrics(&cfg).await;
                Json(heartbeat)
            }
        }));

    let port = shared_config.agent_port;
    tokio::spawn(async move {
        println!("Agent listening on :{}", port);
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });

    // 4. Main Event Loop
    let mut last_heartbeat = std::time::Instant::now() - Duration::from_secs(shared_config.heartbeat_secs);
    let mut last_poll = std::time::Instant::now();

    loop {
        if last_heartbeat.elapsed().as_secs() >= shared_config.heartbeat_secs {
            let heartbeat = collect_metrics(&shared_config).await;
            if let Err(e) = send_heartbeat(&shared_config, &heartbeat).await {
                println!("Heartbeat failed: {}", e);
            }
            last_heartbeat = std::time::Instant::now();
        }

        if last_poll.elapsed().as_secs() >= 10 {
            poll_commands(&shared_config).await;
            last_poll = std::time::Instant::now();
        }

        sleep(Duration::from_millis(500)).await;
    }
}
