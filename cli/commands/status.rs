use clap::Parser;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::config::Config;
use crate::output::{Formatter, OutputFormat};

#[derive(Parser, Debug)]
pub struct StatusArgs {}

#[derive(Debug, Deserialize, Serialize)]
struct MeResponse {
    user_hash_prefix: String,
    tier: String,
    mode: String,
    tenant_id: Option<String>,
    expires_in_secs: i64,
}

#[derive(Debug, Deserialize, Serialize)]
struct EndpointStat {
    endpoint: String,
    count: i64,
    avg_ms: f64,
}

#[derive(Debug, Deserialize, Serialize)]
struct UsageStats {
    total_requests: i64,
    success_rate: f64,
    avg_latency_ms: f64,
    requests_today: i64,
    top_endpoints: Vec<EndpointStat>,
}

#[derive(Debug, Deserialize, Serialize)]
struct PluginListItem {
    plugin_id: Uuid,
    plugin_key: String,
    display_name: String,
    plugin_type: String,
    version: String,
    is_active: bool,
}

#[derive(Debug, Serialize)]
struct StatusCombinedResult {
    api_url: String,
    me: Option<MeResponse>,
    usage: Option<UsageStats>,
    plugins: Option<Vec<PluginListItem>>,
}

pub async fn run(_args: StatusArgs, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    let formatter = Formatter::new(format);
    let config = Config::load();

    let token = match &config.token {
        Some(t) => t,
        None => {
            if format == OutputFormat::Text {
                println!("Senti Developer Platform CLI");
                println!("==================================");
                println!("API Endpoint: {}", config.api_url);
                println!("Connection: Not logged in. Run 'senti-cli login' to authenticate.");
            } else {
                let res = StatusCombinedResult {
                    api_url: config.api_url.clone(),
                    me: None,
                    usage: None,
                    plugins: None,
                };
                formatter.print_success("CLI status", &res);
            }
            return Ok(());
        }
    };

    let client = reqwest::Client::new();

    // 1. Fetch Auth Profile
    let me_url = format!("{}/auth/me", config.api_url);
    let me_resp = client.get(&me_url).bearer_auth(token).send().await?;

    if !me_resp.status().is_success() {
        let status = me_resp.status();
        formatter.print_error(
            &format!("Failed to authenticate with Senti backend (status: {})", status),
            Some("Please check if your token is valid or run 'senti-cli login' again."),
        );
        return Err("Auth failed".into());
    }

    let me_info: MeResponse = me_resp.json().await?;

    // 2. Fetch Usage Stats (Best effort)
    let usage_url = format!("{}/developer/usage", config.api_url);
    let usage_info: Option<UsageStats> = match client.get(&usage_url).bearer_auth(token).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                resp.json().await.ok()
            } else {
                None
            }
        }
        Err(_) => None,
    };

    // 3. Fetch Installed Plugins (Best effort)
    let plugins_url = format!("{}/plugins", config.api_url);
    let plugins_info: Option<Vec<PluginListItem>> = match client.get(&plugins_url).bearer_auth(token).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                resp.json().await.ok()
            } else {
                None
            }
        }
        Err(_) => None,
    };

    let combined = StatusCombinedResult {
        api_url: config.api_url.clone(),
        me: Some(me_info),
        usage: usage_info,
        plugins: plugins_info,
    };

    match format {
        OutputFormat::Json => {
            formatter.print_success("Status summary", &combined);
        }
        OutputFormat::Text => {
            println!("Senti Developer Platform CLI Status");
            println!("==================================");
            println!("API Endpoint:      {}", combined.api_url);
            println!("Connection Status: Connected");

            if let Some(ref me) = combined.me {
                println!("\nActive Profile:");
                println!("  User Hash:       {}", me.user_hash_prefix);
                println!("  Tier:            {}", me.tier);
                println!("  Mode:            {}", me.mode);
                if let Some(ref t_id) = me.tenant_id {
                    println!("  Tenant ID:       {}", t_id);
                }
                println!("  Token Expires:   {}s", me.expires_in_secs);
            }

            if let Some(ref usage) = combined.usage {
                println!("\nDeveloper Usage (Last 30 Days):");
                println!("  Total Requests:  {}", usage.total_requests);
                println!("  Success Rate:    {}%", usage.success_rate);
                println!("  Avg Latency:     {} ms", usage.avg_latency_ms);
                println!("  Requests Today:  {}", usage.requests_today);

                if !usage.top_endpoints.is_empty() {
                    println!("\nTop Endpoints:");
                    let headers = vec!["Endpoint", "Count", "Avg Latency (ms)"];
                    let rows: Vec<Vec<String>> = usage
                        .top_endpoints
                        .iter()
                        .map(|e| vec![e.endpoint.clone(), e.count.to_string(), e.avg_ms.to_string()])
                        .collect();
                    formatter.print_table(&headers, &rows, &usage.top_endpoints);
                }
            }

            if let Some(ref plugins) = combined.plugins {
                println!("\nDeployed Plugins:");
                if plugins.is_empty() {
                    println!("  No plugins deployed.");
                } else {
                    let headers = vec!["Plugin ID", "Key", "Display Name", "Type", "Version", "Active"];
                    let rows: Vec<Vec<String>> = plugins
                        .iter()
                        .map(|p| {
                            vec![
                                p.plugin_id.to_string(),
                                p.plugin_key.clone(),
                                p.display_name.clone(),
                                p.plugin_type.clone(),
                                p.version.clone(),
                                if p.is_active { "Active" } else { "Inactive" }.to_string(),
                            ]
                        })
                        .collect();
                    formatter.print_table(&headers, &rows, plugins);
                }
            }
        }
    }

    Ok(())
}
