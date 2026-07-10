//! core/src/tools/team_state.rs
//!
//! Track 2 [Backend] #58: shared path-resolution helpers for the
//! `team.*` tool category - real reads against real files already
//! produced elsewhere in this repo (the ML training pipeline's dataset
//! stats, the 41 real system-prompt files, docker-compose.yml's actual
//! service definitions, graphify's own real code-graph report), rather
//! than a database or an invented service. Same multi-candidate
//! relative-path search platform_state.rs's AGENT_REGISTRY loader
//! already uses, for the same reason: a test binary or a differently-
//! rooted process shouldn't silently read the wrong file.

use std::path::{Path, PathBuf};

const ROOT_CANDIDATES: [&str; 3] = [".", "..", "../.."];

pub fn find_workspace_file(relative: &str) -> Option<PathBuf> {
    for root in ROOT_CANDIDATES {
        let candidate = Path::new(root).join(relative);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn find_workspace_dir(relative: &str) -> Option<PathBuf> {
    for root in ROOT_CANDIDATES {
        let candidate = Path::new(root).join(relative);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

pub const DATASET_STATS_PATH: &str = "models/senti_ml/training/data/dataset_stats.json";
pub const DOCKER_COMPOSE_PATH: &str = "docker-compose.yml";
pub const GRAPH_REPORT_PATH: &str = "graphify-out/GRAPH_REPORT.md";
pub const PROMPTS_DIR: &str = "registry/prompts";
