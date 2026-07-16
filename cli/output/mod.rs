use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

pub struct Formatter {
    pub format: OutputFormat,
}

impl Formatter {
    pub fn new(format: OutputFormat) -> Self {
        Self { format }
    }

    pub fn print_success<T: Serialize>(&self, message: &str, data: &T) {
        match self.format {
            OutputFormat::Json => {
                let val = serde_json::json!({
                    "success": true,
                    "message": message,
                    "data": data
                });
                println!("{}", serde_json::to_string_pretty(&val).unwrap_or_default());
            }
            OutputFormat::Text => {
                println!("✅ {}", message);
                if let Ok(text) = serde_json::to_string_pretty(data) {
                    println!("{}", text);
                }
            }
        }
    }

    pub fn print_error(&self, message: &str, details: Option<&str>) {
        match self.format {
            OutputFormat::Json => {
                let val = serde_json::json!({
                    "success": false,
                    "error": message,
                    "details": details
                });
                eprintln!("{}", serde_json::to_string_pretty(&val).unwrap_or_default());
            }
            OutputFormat::Text => {
                eprintln!("❌ Error: {}", message);
                if let Some(d) = details {
                    eprintln!("Details: {}", d);
                }
            }
        }
    }

    pub fn print_table<T: Serialize>(&self, headers: &[&str], rows: &[Vec<String>], data: &T) {
        match self.format {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(data).unwrap_or_default());
            }
            OutputFormat::Text => {
                let mut widths = vec![0; headers.len()];
                for (i, h) in headers.iter().enumerate() {
                    widths[i] = h.len();
                }
                for row in rows {
                    for (i, cell) in row.iter().enumerate() {
                        if i < widths.len() {
                            widths[i] = widths[i].max(cell.len());
                        }
                    }
                }

                // Print header
                for (i, h) in headers.iter().enumerate() {
                    print!("{:<width$}  ", h, width = widths[i]);
                }
                println!();

                // Print separator
                for &w in &widths {
                    print!("{}  ", "-".repeat(w));
                }
                println!();

                // Print rows
                for row in rows {
                    for (i, cell) in row.iter().enumerate() {
                        if i < widths.len() {
                            print!("{:<width$}  ", cell, width = widths[i]);
                        }
                    }
                    println!();
                }
            }
        }
    }
}
