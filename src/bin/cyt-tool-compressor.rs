use std::io::{self, Read, Write};

use clap::{Parser, Subcommand};
use cyt_tool_compressor::types::TransformOptions;
use cyt_tool_compressor::{protocol_from_str, transform};
use serde_json::{Value, json};

#[derive(Parser)]
#[command(
    name = "cyt-tool-compressor",
    about = "Compress MCP tool payloads on LLM API requests"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Transform stdin JSON request body; write JSON result to stdout.
    Transform {
        /// Protocol: anthropic/message | openai/completions | openai/responses
        #[arg(long)]
        protocol: String,
        /// Optional JSON file with TransformOptions
        #[arg(long, value_name = "FILE")]
        options: Option<String>,
    },
}

fn read_stdin_json() -> Result<Value, String> {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| format!("stdin read failed: {e}"))?;
    if buf.trim().is_empty() {
        return Err("empty stdin".into());
    }
    serde_json::from_str(&buf).map_err(|e| format!("stdin JSON parse failed: {e}"))
}

fn load_options(path: Option<&str>) -> Result<TransformOptions, String> {
    let Some(path) = path else {
        return Ok(TransformOptions::default());
    };
    let raw = std::fs::read_to_string(path).map_err(|e| format!("options file: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("options JSON: {e}"))
}

fn main() {
    let cli = Cli::parse();
    let exit_code = match cli.command {
        Commands::Transform { protocol, options } => {
            if let Err(msg) = run_transform(&protocol, options.as_deref()) {
                eprintln!("{msg}");
                1
            } else {
                0
            }
        }
    };
    std::process::exit(exit_code);
}

fn run_transform(protocol: &str, options_path: Option<&str>) -> Result<(), String> {
    let protocol = protocol_from_str(protocol).map_err(|e| e.to_string())?;
    let body = read_stdin_json()?;
    let options = load_options(options_path)?;
    let pass_through = options.pass_through_on_error;
    let result = transform(protocol, &body, &options).map_err(|e| e.to_string())?;
    let out = json!({
        "body": result.body,
        "report": result.report,
    });
    let text = serde_json::to_string(&out).map_err(|e| e.to_string())?;
    io::stdout()
        .write_all(text.as_bytes())
        .and_then(|_| io::stdout().write_all(b"\n"))
        .map_err(|e| e.to_string())?;
    if result.report.status == cyt_tool_compressor::TransformStatus::Failed && !pass_through {
        return Err(result
            .report
            .error
            .unwrap_or_else(|| "transform failed".into()));
    }
    Ok(())
}
