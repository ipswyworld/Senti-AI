use std::fs;
use clap::Parser;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::config::Config;
use crate::output::{Formatter, OutputFormat};

#[derive(Parser, Debug)]
pub struct DeployArgs {
    /// Path to the plugin manifest JSON file
    pub manifest_path: String,

    /// Automatically activate the plugin after deployment
    #[arg(long)]
    pub activate: bool,

    /// Publish the plugin to the public marketplace (requires platform-wide admin)
    #[arg(long)]
    pub publish: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct ManifestInfo {
    #[serde(alias = "pack_key", alias = "plugin_key")]
    plugin_key: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    #[serde(alias = "category", alias = "plugin_type")]
    plugin_type: Option<String>,
    version: Option<String>,
    mcp_connection_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct PluginListItem {
    plugin_id: Uuid,
    plugin_key: String,
    display_name: String,
    plugin_type: String,
    version: String,
    is_active: bool,
}

#[derive(Debug, Serialize)]
struct DeployResult {
    plugin_id: Uuid,
    plugin_key: String,
    status: String,
    activated: bool,
    published: bool,
}

pub async fn run(args: DeployArgs, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    let formatter = Formatter::new(format);
    let config = Config::load();

    let token = match &config.token {
        Some(t) => t,
        None => {
            formatter.print_error("Not logged in. Please run 'senti-cli login' first.", None);
            return Err("Not logged in".into());
        }
    };

    // 1. Read and parse manifest
    let content = fs::read_to_string(&args.manifest_path)?;
    let full_manifest: serde_json::Value = serde_json::from_str(&content)?;
    
    // Extract metadata
    let manifest_info: ManifestInfo = serde_json::from_value(full_manifest.clone())?;
    
    let plugin_key = manifest_info.plugin_key.clone().ok_or("manifest missing 'plugin_key' or 'pack_key'")?;
    let display_name = manifest_info.display_name.clone().unwrap_or_else(|| plugin_key.clone());
    let description = manifest_info.description.clone();
    let plugin_type = manifest_info.plugin_type.clone().unwrap_or_else(|| "connector".to_string());
    let version = manifest_info.version.clone().unwrap_or_else(|| "1.0.0".to_string());

    let client = reqwest::Client::new();

    // 2. Fetch existing plugins to check if we should do update or install
    let list_url = format!("{}/plugins", config.api_url);
    let list_response = client
        .get(&list_url)
        .bearer_auth(token)
        .send()
        .await?;

    if !list_response.status().is_success() {
        let status = list_response.status();
        let details: serde_json::Value = list_response.json().await.unwrap_or_default();
        formatter.print_error(
            &format!("Failed to retrieve plugins list: status {}", status),
            details["message"].as_str(),
        );
        return Err("Failed to query plugins".into());
    }

    let existing_plugins: Vec<PluginListItem> = list_response.json().await?;
    let existing_match = existing_plugins.iter().find(|p| p.plugin_key == plugin_key);

    let (plugin_id, deploy_status) = if let Some(existing) = existing_match {
        // Perform UPDATE (PATCH)
        let update_url = format!("{}/plugins/{}", config.api_url, existing.plugin_id);
        let update_payload = serde_json::json!({
            "display_name": display_name,
            "description": description,
            "manifest": full_manifest
        });

        let patch_response = client
            .patch(&update_url)
            .bearer_auth(token)
            .json(&update_payload)
            .send()
            .await?;

        if !patch_response.status().is_success() {
            let status = patch_response.status();
            let details: serde_json::Value = patch_response.json().await.unwrap_or_default();
            formatter.print_error(
                &format!("Failed to update plugin config: status {}", status),
                details["message"].as_str(),
            );
            return Err("Failed to update plugin".into());
        }

        (existing.plugin_id, "updated".to_string())
    } else {
        // Perform INSTALL (POST)
        let install_payload = serde_json::json!({
            "plugin_key": plugin_key,
            "display_name": display_name,
            "description": description,
            "plugin_type": plugin_type,
            "version": version,
            "manifest": full_manifest,
            "mcp_connection_id": manifest_info.mcp_connection_id
        });

        let post_response = client
            .post(&list_url)
            .bearer_auth(token)
            .json(&install_payload)
            .send()
            .await?;

        if !post_response.status().is_success() {
            let status = post_response.status();
            let details: serde_json::Value = post_response.json().await.unwrap_or_default();
            formatter.print_error(
                &format!("Failed to deploy plugin: status {}", status),
                details["message"].as_str(),
            );
            return Err("Failed to deploy plugin".into());
        }

        let res_val: serde_json::Value = post_response.json().await?;
        let pid_str = res_val["plugin_id"]
            .as_str()
            .ok_or("API returned missing or invalid plugin_id")?;
        let pid = Uuid::parse_str(pid_str)?;
        (pid, "installed".to_string())
    };

    let mut activated = false;
    let mut published = false;

    // 3. Optional activation
    if args.activate {
        let act_url = format!("{}/plugins/{}/activate", config.api_url, plugin_id);
        let act_response = client
            .post(&act_url)
            .bearer_auth(token)
            .send()
            .await?;

        if act_response.status().is_success() {
            activated = true;
        } else {
            let details: serde_json::Value = act_response.json().await.unwrap_or_default();
            formatter.print_error(
                "Plugin deployed but activation failed",
                details["message"].as_str(),
            );
        }
    }

    // 4. Optional publishing
    if args.publish {
        let pub_url = format!("{}/plugins/{}/publish", config.api_url, plugin_id);
        let pub_response = client
            .post(&pub_url)
            .bearer_auth(token)
            .send()
            .await?;

        if pub_response.status().is_success() {
            published = true;
        } else {
            let details: serde_json::Value = pub_response.json().await.unwrap_or_default();
            formatter.print_error(
                "Plugin deployed but publishing failed",
                details["message"].as_str(),
            );
        }
    }

    let result = DeployResult {
        plugin_id,
        plugin_key,
        status: deploy_status.clone(),
        activated,
        published,
    };

    formatter.print_success(
        &format!("Plugin successfully deployed (status: {})", deploy_status),
        &result,
    );

    Ok(())
}
