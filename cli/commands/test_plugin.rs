use std::fs;
use clap::Parser;
use serde::Serialize;
use crate::config::Config;
use crate::output::{Formatter, OutputFormat};

#[derive(Parser, Debug)]
pub struct TestArgs {
    /// Path to the plugin manifest JSON file
    pub manifest_path: String,

    /// Run live diagnostics against the backend platform
    #[arg(long)]
    pub live: bool,
}

#[derive(Debug, Serialize)]
struct TestResult {
    manifest_parsed: bool,
    metadata_valid: bool,
    plugin_key: Option<String>,
    plugin_type: Option<String>,
    errors: Vec<String>,
    warnings: Vec<String>,
    live_diagnostic: Option<LiveDiagnosticResult>,
}

#[derive(Debug, Serialize)]
struct LiveDiagnosticResult {
    connected: bool,
    token_valid: bool,
    backend_validation: Option<String>,
    mcp_connection_ok: Option<bool>,
}

pub async fn run(args: TestArgs, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    let formatter = Formatter::new(format);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // 1. Local Syntactic Checks
    let content = match fs::read_to_string(&args.manifest_path) {
        Ok(c) => c,
        Err(e) => {
            formatter.print_error(
                &format!("Failed to read manifest file: {}", args.manifest_path),
                Some(&e.to_string()),
            );
            return Err(e.into());
        }
    };

    let manifest_val: serde_json::Value = match serde_json::from_str(&content) {
        Ok(val) => val,
        Err(e) => {
            errors.push(format!("JSON parsing failed: {}", e));
            let res = TestResult {
                manifest_parsed: false,
                metadata_valid: false,
                plugin_key: None,
                plugin_type: None,
                errors,
                warnings,
                live_diagnostic: None,
            };
            formatter.print_success("Plugin test completed with parsing errors", &res);
            return Ok(());
        }
    };

    // 2. Local Semantic Checks
    let mut plugin_key = None;
    let mut plugin_type = None;
    let mut metadata_valid = true;

    if let Some(obj) = manifest_val.as_object() {
        let key = obj.get("plugin_key").or_else(|| obj.get("pack_key"));
        if let Some(k) = key {
            if let Some(k_str) = k.as_str() {
                plugin_key = Some(k_str.to_string());
                if k_str.trim().is_empty() {
                    errors.push("plugin_key cannot be empty".to_string());
                    metadata_valid = false;
                }
            } else {
                errors.push("plugin_key must be a string".to_string());
                metadata_valid = false;
            }
        } else {
            errors.push("Missing required field 'plugin_key' or 'pack_key'".to_string());
            metadata_valid = false;
        }

        let ptype = obj.get("plugin_type").or_else(|| obj.get("category"));
        if let Some(pt) = ptype {
            if let Some(pt_str) = pt.as_str() {
                plugin_type = Some(pt_str.to_string());
                // Valid categories in senti_v2
                let valid_types = ["agent", "dashboard", "connector", "workflow", "pack"];
                if !valid_types.contains(&pt_str) {
                    warnings.push(format!(
                        "Plugin type '{}' is non-standard. Expected one of: {:?}",
                        pt_str, valid_types
                    ));
                }
            } else {
                errors.push("plugin_type must be a string".to_string());
                metadata_valid = false;
            }
        } else {
            errors.push("Missing required field 'plugin_type' or 'category'".to_string());
            metadata_valid = false;
        }

        if obj.get("display_name").is_none() {
            warnings.push("Missing 'display_name'. It will default to the plugin key.".to_string());
        }

        if obj.get("version").is_none() {
            warnings.push("Missing 'version'. It will default to '1.0.0'.".to_string());
        }
    } else {
        errors.push("Manifest root must be a JSON object".to_string());
        metadata_valid = false;
    }

    // 3. Live diagnostics if requested
    let mut live_diagnostic = None;
    if args.live {
        let config = Config::load();
        let client = reqwest::Client::new();

        let mut diag = LiveDiagnosticResult {
            connected: false,
            token_valid: false,
            backend_validation: None,
            mcp_connection_ok: None,
        };

        if let Some(ref token) = config.token {
            diag.token_valid = true;
            
            // Try contacting backend health or me endpoint
            let me_url = format!("{}/auth/me", config.api_url);
            let resp = client.get(&me_url).bearer_auth(token).send().await;
            
            match resp {
                Ok(r) => {
                    if r.status().is_success() {
                        diag.connected = true;
                        
                        // If it has mcp connection id, let's verify if the MCP connection works
                        if let Some(mcp_conn_id) = manifest_val.get("mcp_connection_id").and_then(|v| v.as_str()) {
                            let mcp_url = format!("{}/mcp/connections", config.api_url);
                            if let Ok(mcp_resp) = client.get(&mcp_url).bearer_auth(token).send().await {
                                if mcp_resp.status().is_success() {
                                    if let Ok(connections) = mcp_resp.json::<serde_json::Value>().await {
                                        let found = connections.as_array().map_or(false, |arr| {
                                            arr.iter().any(|c| c["connection_id"].as_str() == Some(mcp_conn_id))
                                        });
                                        diag.mcp_connection_ok = Some(found);
                                        if !found {
                                            warnings.push(format!(
                                                "mcp_connection_id '{}' specified in manifest is not registered in the tenant's connections list",
                                                mcp_conn_id
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        warnings.push("Backend returned auth error (token might be expired)".to_string());
                    }
                }
                Err(e) => {
                    errors.push(format!("Failed to connect to backend: {}", e));
                }
            }
        } else {
            errors.push("Not logged in. Live diagnostics require a valid session.".to_string());
        }
        live_diagnostic = Some(diag);
    }

    let result = TestResult {
        manifest_parsed: true,
        metadata_valid,
        plugin_key,
        plugin_type,
        errors: errors.clone(),
        warnings,
        live_diagnostic,
    };

    if errors.is_empty() {
        formatter.print_success("Plugin test completed successfully (no errors found)", &result);
    } else {
        formatter.print_success("Plugin test completed with validation errors", &result);
    }

    Ok(())
}
