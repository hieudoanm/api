use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use open_api_core::{
    convert_openapi, merge_variables, parse_http, parse_http_env, prepare_http, select_http,
    ClientFormat, ConvertOptions,
};
use open_api_mcp::http_exec;
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "open-api")]
#[command(
    version = concat!(env!("CARGO_PKG_VERSION"), " (build ", env!("BUILD_TIME"), ")")
)]
#[command(about = "Convert OpenAPI specs to API client collections")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert an OpenAPI JSON/YAML document into API client formats
    Convert {
        /// OpenAPI file path, or `-` for stdin
        input: String,
        /// Output directory (default: ./open-api-collections)
        #[arg(
            short,
            long = "out",
            visible_alias = "output",
            default_value = "open-api-collections"
        )]
        output: PathBuf,
        /// Comma-separated client formats: postman, bruno, insomnia, hoppscotch, rest-client, thunder-client, yaak, hurl, kreya, curl, all
        #[arg(short, long, value_delimiter = ',')]
        format: Vec<String>,
        /// Collection name override
        #[arg(long)]
        name: Option<String>,
        /// Base URL override
        #[arg(long)]
        base_url: Option<String>,
    },
    /// Generate browsable API documentation (HTML) from an OpenAPI document
    Preview {
        /// OpenAPI file path, or `-` for stdin
        input: String,
        /// Output directory (default: ./open-api-docs)
        #[arg(
            short,
            long = "out",
            visible_alias = "output",
            default_value = "open-api-docs"
        )]
        output: PathBuf,
        /// Comma-separated preview formats: swagger-ui, redoc, scalar, stoplight, rapidoc, all
        #[arg(short, long, value_delimiter = ',')]
        format: Vec<String>,
        /// Collection name override
        #[arg(long)]
        name: Option<String>,
    },
    /// List supported output formats
    Formats,
    /// Execute requests from a `.http` file (REST Client / JetBrains format)
    Run {
        /// .http file path, or `-` for stdin
        input: String,
        /// Request selector: name or 1-based index; omit or `all` for every request
        #[arg(short, long)]
        request: Option<String>,
        /// Extra variable `key=value` (repeatable; highest precedence)
        #[arg(short = 'v', long = "var", value_name = "KEY=VALUE")]
        vars: Vec<String>,
        /// Load variables from a KEY=VALUE env file
        #[arg(long)]
        env_file: Option<PathBuf>,
        /// Emit machine-readable JSON instead of text
        #[arg(long)]
        json: bool,
    },
    /// Run the MCP server over stdio (JSON-RPC 2.0)
    Mcp,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("open.api: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Formats => {
            for format in ClientFormat::ALL {
                println!("{}", format.as_str());
            }
        }
        Commands::Run {
            input,
            request,
            vars,
            env_file,
            json,
        } => run_http(&input, request.as_deref(), &vars, env_file.as_deref(), json)?,
        Commands::Mcp => {
            open_api_mcp::serve().context("MCP server failed")?;
        }
        Commands::Convert {
            input,
            output,
            format,
            name,
            base_url,
        } => {
            let formats = if format.is_empty() {
                vec![ClientFormat::Postman]
            } else {
                parse_formats(
                    &format,
                    &ClientFormat::CLIENTS,
                    "postman, bruno, insomnia, hoppscotch, rest-client, thunder-client, yaak, hurl, kreya, curl",
                )?
            };
            run_conversion(
                &input,
                &output,
                formats,
                ConvertOptions {
                    collection_name: name,
                    base_url,
                },
            )?;
        }
        Commands::Preview {
            input,
            output,
            format,
            name,
        } => {
            let formats = if format.is_empty() {
                vec![ClientFormat::SwaggerUi]
            } else {
                parse_formats(
                    &format,
                    &ClientFormat::PREVIEWS,
                    "swagger-ui, redoc, scalar, stoplight, rapidoc",
                )?
            };
            run_conversion(
                &input,
                &output,
                formats,
                ConvertOptions {
                    collection_name: name,
                    base_url: None,
                },
            )?;
        }
    }
    Ok(())
}

fn run_conversion(
    input: &str,
    output: &Path,
    formats: Vec<ClientFormat>,
    options: ConvertOptions,
) -> Result<()> {
    let source = read_input(input)?;
    let mut files = Vec::new();
    for format in formats {
        files.extend(convert_openapi(&source, format, &options)?);
    }
    write_files(output, files)
}

fn read_input(input: &str) -> Result<String> {
    if input == "-" {
        let mut source = String::new();
        io::stdin()
            .read_to_string(&mut source)
            .context("failed to read OpenAPI document from stdin")?;
        Ok(source)
    } else {
        fs::read_to_string(input)
            .with_context(|| format!("failed to read OpenAPI document {input}"))
    }
}

fn parse_formats(
    values: &[String],
    allowed: &[ClientFormat],
    hint: &str,
) -> Result<Vec<ClientFormat>> {
    let mut formats = Vec::new();
    for value in values {
        for part in value.split(',') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.eq_ignore_ascii_case("all") {
                for format in allowed {
                    if !formats.contains(format) {
                        formats.push(*format);
                    }
                }
                continue;
            }
            let format = ClientFormat::parse(trimmed)
                .filter(|format| allowed.contains(format))
                .with_context(|| {
                    format!("unsupported format {trimmed}; expected one of: {hint}")
                })?;
            if !formats.contains(&format) {
                formats.push(format);
            }
        }
    }
    Ok(formats)
}

fn write_files(output: &Path, files: Vec<open_api_core::ConversionFile>) -> Result<()> {
    let mut count = 0usize;
    for file in files {
        let dir = output.join(file.format.as_str());
        let path = dir.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        fs::write(&path, file.content)
            .with_context(|| format!("failed to write {}", path.display()))?;
        eprintln!("wrote {}", path.display());
        count += 1;
    }
    println!("wrote {count} file(s) to {}", output.display());
    Ok(())
}

fn parse_var_args(values: &[String]) -> Result<HashMap<String, String>> {
    let mut vars = HashMap::new();
    for value in values {
        let (key, val) = value
            .split_once('=')
            .with_context(|| format!("invalid --var {value:?}; expected KEY=VALUE"))?;
        let key = key.trim();
        if key.is_empty() {
            anyhow::bail!("invalid --var {value:?}; empty key");
        }
        vars.insert(key.to_string(), val.trim().to_string());
    }
    Ok(vars)
}

fn run_http(
    input: &str,
    request: Option<&str>,
    vars: &[String],
    env_file: Option<&Path>,
    json: bool,
) -> Result<()> {
    let source = read_input(input)?;
    let file = parse_http(&source)?;

    let mut env = HashMap::new();
    if let Some(path) = env_file {
        let text = fs::read_to_string(path)
            .with_context(|| format!("failed to read env file {}", path.display()))?;
        env.extend(parse_http_env(&text));
    }
    let mut variables = merge_variables(&env, &file.variables);
    variables.extend(parse_var_args(vars)?);

    let selected = select_http(&file, request.unwrap_or(""))?;
    let mut had_error = false;
    let mut results = Vec::new();

    for (index, req) in selected.iter().enumerate() {
        let prepared = prepare_http(req, &variables);
        for name in &prepared.unresolved_variables {
            eprintln!(
                "warning: request {} has unresolved variable {{{}}}",
                req.name.as_deref().unwrap_or(&index.to_string()),
                name
            );
        }

        let label = req
            .name
            .clone()
            .unwrap_or_else(|| format!("request {}", index + 1));
        let entry = match http_exec::execute(&prepared) {
            Ok(resp) => {
                if !json {
                    println!("### {label}");
                    println!("{} {}", prepared.method, prepared.url);
                    println!();
                    println!(
                        "→ {} {} ({} ms)",
                        resp.status,
                        if resp.reason.is_empty() {
                            String::new()
                        } else {
                            resp.reason.clone()
                        },
                        resp.elapsed_ms
                    );
                    for (name, value) in &resp.headers {
                        println!("{name}: {value}");
                    }
                    println!();
                    if !resp.body.is_empty() {
                        println!("{}", resp.body);
                    }
                    println!();
                }
                serde_json::json!({
                    "name": req.name,
                    "method": prepared.method,
                    "url": prepared.url,
                    "unresolved_variables": prepared.unresolved_variables,
                    "response": {
                        "status": resp.status,
                        "reason": resp.reason,
                        "headers": resp.headers,
                        "body": resp.body,
                        "elapsed_ms": resp.elapsed_ms,
                    }
                })
            }
            Err(e) => {
                had_error = true;
                if !json {
                    println!("### {label}");
                    println!("{} {}", prepared.method, prepared.url);
                    println!();
                    println!("error: {e}");
                    println!();
                }
                serde_json::json!({
                    "name": req.name,
                    "method": prepared.method,
                    "url": prepared.url,
                    "unresolved_variables": prepared.unresolved_variables,
                    "error": e,
                })
            }
        };
        results.push(entry);
    }

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({"requests": results}))?
        );
    }
    if had_error {
        anyhow::bail!("one or more requests failed");
    }
    Ok(())
}
