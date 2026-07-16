use std::io::{self, Write};
use clap::Parser;
use serde::{Deserialize, Serialize};
use crate::config::Config;
use crate::output::{Formatter, OutputFormat};

#[derive(Parser, Debug)]
pub struct LoginArgs {
    /// Phone number (e.g. 0712345678) for personal account login
    #[arg(long)]
    pub phone: Option<String>,

    /// Email address for business account login
    #[arg(long)]
    pub email: Option<String>,

    /// Custom API URL to override the default
    #[arg(long)]
    pub api_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuthResponse {
    token: String,
    user_hash: String,
    tier: String,
    expires_in: i64,
}

pub async fn run(args: LoginArgs, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    let formatter = Formatter::new(format);
    let mut config = Config::load();

    if let Some(ref api_url) = args.api_url {
        config.api_url = api_url.clone();
    }

    let mut phone = args.phone;
    let mut email = args.email;

    // Prompt if neither was provided
    if phone.is_none() && email.is_none() {
        print!("Enter phone number (for personal) or email address (for business): ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let trimmed = input.trim().to_string();

        if trimmed.contains('@') {
            email = Some(trimmed);
        } else {
            phone = Some(trimmed);
        }
    }

    let client = reqwest::Client::new();
    let url = if email.is_some() {
        format!("{}/auth/business/login", config.api_url)
    } else {
        format!("{}/auth/login", config.api_url)
    };

    let payload = if let Some(ref email_addr) = email {
        serde_json::json!({ "email": email_addr })
    } else {
        serde_json::json!({ "phone": phone.as_ref().unwrap() })
    };

    let response = client
        .post(&url)
        .json(&payload)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let err_body: serde_json::Value = response.json().await.unwrap_or_default();
        let msg = err_body["message"]
            .as_str()
            .unwrap_or("Authentication failed");
        formatter.print_error(
            &format!("Authentication failed with status {}", status),
            Some(msg),
        );
        return Err("Authentication failed".into());
    }

    let auth_res: AuthResponse = response.json().await?;

    config.token = Some(auth_res.token.clone());
    config.save()?;

    formatter.print_success(
        &format!("Login successful (tier: {})", auth_res.tier),
        &auth_res,
    );

    Ok(())
}
