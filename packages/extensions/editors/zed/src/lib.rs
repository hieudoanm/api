// open.api — Zed extension.
//
// Zed's extension API has no file-write surface for worktrees (only
// read-text-file, process spawn, downloads into the extension dir, and
// slash-command text output), so the extension embeds `open-api-core` directly and
// returns the converted files' contents as slash-command text — the assistant
// (or the user) can then write them where needed.
//
// Commands:
//   /open-api <spec.yaml|json> [format|all]  convert and emit files as text
//   /open-api-formats                        list supported formats

use open_api_core::{
    convert_openapi, convert_openapi_all, parse_http, prepare_http, select_http, ClientFormat,
    ConvertOptions, HttpRequest,
};
use zed_extension_api::{self as zed, http_client};

struct OpenApiExtension;

impl zed::Extension for OpenApiExtension {
    fn new() -> Self {
        Self
    }

    fn run_slash_command(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
        worktree: Option<&zed::Worktree>,
    ) -> zed::Result<zed::SlashCommandOutput> {
        match command.name.as_str() {
            "open-api" => convert(&args, worktree),
            "open-api-formats" => Ok(formats_output()),
            "open-api-run" => run_http(&args, worktree),
            other => Err(format!("unknown command: {other}")),
        }
    }

    fn complete_slash_command_argument(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
    ) -> zed::Result<Vec<zed::SlashCommandArgumentCompletion>> {
        // /open-api <spec> [format] — complete format names for the second arg.
        if command.name == "open-api" && args.len() == 1 {
            return Ok(ClientFormat::ALL
                .iter()
                .map(|format| zed::SlashCommandArgumentCompletion {
                    label: format.as_str().to_string(),
                    new_text: format.as_str().to_string(),
                    run_command: false,
                })
                .collect());
        }
        Ok(vec![])
    }
}

fn formats_output() -> zed::SlashCommandOutput {
    let list = ClientFormat::ALL
        .iter()
        .map(|format| format.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    zed::SlashCommandOutput {
        text: format!(
            "open.api supports these formats: {list}\n\nUse `/open-api <spec> [format|all]` to convert."
        ),
        sections: vec![],
    }
}

fn convert(
    args: &[String],
    worktree: Option<&zed::Worktree>,
) -> zed::Result<zed::SlashCommandOutput> {
    let rel = args
        .first()
        .ok_or("usage: /open-api <spec.json|yaml> [format|all]")?;
    let lower = rel.to_lowercase();
    if !(lower.ends_with(".json") || lower.ends_with(".yaml") || lower.ends_with(".yml")) {
        return Err("expected a .json, .yaml or .yml OpenAPI spec path".into());
    }

    let worktree = worktree.ok_or("no worktree available")?;
    let path = format!("{}/{}", worktree.root_path().trim_end_matches('/'), rel);
    let source = worktree.read_text_file(&path)?;

    let options = ConvertOptions {
        collection_name: None,
        base_url: None,
    };
    let files = match args.get(1).map(String::as_str) {
        None | Some("postman") => {
            convert_openapi(&source, ClientFormat::Postman, &options).map_err(|e| e.to_string())?
        }
        Some("all") => convert_openapi_all(&source, &options).map_err(|e| e.to_string())?,
        Some(name) => {
            let format = ClientFormat::parse(name)
                .ok_or_else(|| format!("unsupported format: {name} (try /open-api-formats)"))?;
            convert_openapi(&source, format, &options).map_err(|e| e.to_string())?
        }
    };

    let mut text = format!("Converted `{rel}` — {} file(s):\n", files.len());
    for file in &files {
        text.push_str(&format!(
            "\n### {}\n```\n{}\n```\n",
            file.path, file.content
        ));
    }
    Ok(zed::SlashCommandOutput {
        text,
        sections: vec![],
    })
}

fn http_method(method: &str) -> Result<http_client::HttpMethod, String> {
    match method.to_ascii_uppercase().as_str() {
        "GET" => Ok(http_client::HttpMethod::Get),
        "HEAD" => Ok(http_client::HttpMethod::Head),
        "POST" => Ok(http_client::HttpMethod::Post),
        "PUT" => Ok(http_client::HttpMethod::Put),
        "DELETE" => Ok(http_client::HttpMethod::Delete),
        "OPTIONS" => Ok(http_client::HttpMethod::Options),
        "PATCH" => Ok(http_client::HttpMethod::Patch),
        other => Err(format!("unsupported method for Zed http_client: {other}")),
    }
}

fn run_http(
    args: &[String],
    worktree: Option<&zed::Worktree>,
) -> zed::Result<zed::SlashCommandOutput> {
    let rel = args
        .first()
        .ok_or("usage: /open-api-run <file.http> [request-name-or-index]")?;
    if !rel.to_lowercase().ends_with(".http") && !rel.to_lowercase().ends_with(".rest") {
        return Err("expected a .http or .rest file path".into());
    }
    let worktree = worktree.ok_or("no worktree available")?;
    let path = format!("{}/{}", worktree.root_path().trim_end_matches('/'), rel);
    let source = worktree.read_text_file(&path)?;

    let file = parse_http(&source).map_err(|e| e.to_string())?;
    let selector = args.get(1).map(String::as_str).unwrap_or("");
    let selected: Vec<&HttpRequest> = select_http(&file, selector).map_err(|e| e.to_string())?;

    // File `@vars` are the only variable source in Zed for now.
    let vars: std::collections::HashMap<String, String> = file
        .variables
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let mut text = String::new();
    for req in selected {
        let prepared = prepare_http(req, &vars);
        let label = req.name.clone().unwrap_or_else(|| prepared.method.clone());
        text.push_str(&format!(
            "### {label}\n{} {}\n\n",
            prepared.method, prepared.url
        ));
        if !prepared.unresolved_variables.is_empty() {
            text.push_str(&format!(
                "! unresolved variables: {}\n\n",
                prepared
                    .unresolved_variables
                    .iter()
                    .map(|v| format!("{{{{{v}}}}}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let method = match http_method(&prepared.method) {
            Ok(m) => m,
            Err(e) => {
                text.push_str(&format!("error: {e}\n\n"));
                continue;
            }
        };
        let mut builder = http_client::HttpRequest::builder()
            .method(method)
            .url(prepared.url.clone())
            .headers(
                prepared
                    .headers
                    .iter()
                    .map(|h| (h.name.clone(), h.value.clone())),
            )
            .redirect_policy(http_client::RedirectPolicy::FollowLimit(10));
        if let Some(body) = &prepared.body {
            builder = builder.body(body.clone().into_bytes());
        }
        match builder.build().and_then(|req| req.fetch()) {
            Ok(resp) => {
                for (name, value) in &resp.headers {
                    text.push_str(&format!("{name}: {value}\n"));
                }
                text.push('\n');
                text.push_str(&String::from_utf8_lossy(&resp.body));
                text.push_str("\n\n");
            }
            Err(e) => text.push_str(&format!("error: {e}\n\n")),
        }
    }

    Ok(zed::SlashCommandOutput {
        text,
        sections: vec![],
    })
}

zed::register_extension!(OpenApiExtension);
