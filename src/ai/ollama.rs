use reqwest::blocking::Client;
use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug)]
pub struct Ollama {
    url: String,
    model: String,
    client: Client,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

#[derive(Debug, Deserialize)]
pub struct AiResult {
    pub inputs: Vec<String>,
}

impl Ollama {
    pub fn new() -> Option<Self> {
        let url = env::var("BIOSTUDY_OLLAMA_URL").ok()?;
        let model = env::var("BIOSTUDY_OLLAMA_MODEL").unwrap_or_else(|_| "llama3".to_string());

        if !url.starts_with("http") {
            eprintln!("⚠️ BIOSTUDY_OLLAMA_URL must start with http:// or https://");
            return None;
        }

        Some(Self {
            url: url.trim_end_matches('/').to_string(),
            model,
            client: Client::new(),
        })
    }

    pub fn analyze_script(&self, script_path: &Path) -> Result<AiResult, String> {
        let prompt = self.build_prompt(script_path);
        self.analyze(&prompt)
    }

    fn analyze(&self, prompt: &str) -> Result<AiResult, String> {
        let endpoint = format!("{}/api/generate", self.url);

        let res = self.client
            .post(&endpoint)
            .json(&serde_json::json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false
            }))
            .send()
            .map_err(|e| format!("Ollama connection failed: {e}"))?;

        let raw: OllamaResponse = res
            .json()
            .map_err(|e| format!("Invalid Ollama response JSON: {e}"))?;

        serde_json::from_str::<AiResult>(&raw.response)
            .map_err(|e| format!("Invalid AI JSON: {e}\n{}", raw.response))
    }

    fn build_prompt(&self, script_path: &Path) -> String {
        let content = read_top_lines(script_path, 100)
            .unwrap_or_else(|e| format!("<<FAILED TO READ FILE: {e}>>"));

        format!(r#"
You are a bioinformatics file provenance assistant.

Extract file paths that are used as INPUTS.
Return ONLY strict JSON in this exact format:

{{ "inputs": ["path1", "path2"] }}

SCRIPT PATH:
{path}

SCRIPT (first 100 lines):
--------------------------------
{content}
--------------------------------
"#,
            path = script_path.display(),
            content = content
        )
    }
}

fn read_top_lines(path: &Path, max_lines: usize) -> Result<String, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut lines = String::new();
    for (i, line) in reader.lines().enumerate() {
        if i >= max_lines {
            break;
        }
        lines.push_str(&line?);
        lines.push('\n');
    }
    Ok(lines)
}
