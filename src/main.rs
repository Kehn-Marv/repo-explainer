use clap::Parser;
use dotenv::dotenv;
use reqwest::header::{AUTHORIZATION, USER_AGENT, CONTENT_TYPE};
use serde_json::json;
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use base64::Engine;
use serde::{Deserialize, Serialize};
use chrono::Local;

// Config struct for loading settings from config file
#[derive(Debug, Serialize, Deserialize)]
struct Config {
    readme_length: Option<usize>,
    cache_enabled: Option<bool>,
    cache_dir: Option<String>,
}

// Cache entry struct
#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry {
    repo_path: String,
    explanation: String,
    cached_at: String,
}

#[derive(Parser, Debug)]
#[command(version, about = "Explains GitHub repositories using Google Gemini.")]
struct Args {
    #[arg(short, long)]
    url: String,
    
    #[arg(short, long, default_value = "text")]
    format: String,
    
    #[arg(long, default_value = "true")]
    use_cache: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenv().ok();
    
    let config = load_config().unwrap_or_else(|_| {
        Config {
            readme_length: Some(8000),
            cache_enabled: Some(true),
            cache_dir: Some(".cache".to_string()),
        }
    });
    
    let args = Args::parse();
    let repo_url = args.url;

    println!("{} 🔍 Analyzing repository: {}", Local::now().format("%H:%M:%S"), repo_url);

    let repo_path = repo_url
        .trim_start_matches("https://github.com/")
        .trim_end_matches(".git");

    if args.use_cache && config.cache_enabled.unwrap_or(true) {
        match load_from_cache(repo_path, &config) {
            Ok(cached) => {
                println!("{} 📦 Using cached result", Local::now().format("%H:%M:%S"));
                print_result(repo_path, &cached.explanation, &args.format)?;
                return Ok(());
            }
            Err(_) => {
                // cache not found, continue
            }
        }
    }

    println!("{} 📡 Fetching data from GitHub...", Local::now().format("%H:%M:%S"));
    let client = reqwest::Client::new();
    
    let github_token = env::var("GITHUB_TOKEN").unwrap_or_else(|_| {
        eprintln!("⚠️  GITHUB_TOKEN not set. You might hit rate limits.");
        "".to_string()
    });

    let readme_content = match fetch_github_readme(&client, repo_path, &github_token).await {
        Ok(content) => content,
        Err(e) => {
            eprintln!("❌ Failed to fetch README: {}", e);
            "No README found.".to_string()
        }
    };

    let languages = match fetch_github_languages(&client, repo_path, &github_token).await {
        Ok(langs) => langs,
        Err(e) => {
            eprintln!("❌ Failed to fetch languages: {}", e);
            "{}".to_string()
        }
    };

    println!("{} ✨ Asking Gemini to explain...", Local::now().format("%H:%M:%S"));
    let api_key = env::var("GEMINI_API_KEY")
        .map_err(|_| "GEMINI_API_KEY must be set in .env or as environment variable")?;
    
    let readme_len = config.readme_length.unwrap_or(8000);
    let explanation = explain_with_gemini(&client, &readme_content, &languages, &api_key, readme_len).await?;

    if config.cache_enabled.unwrap_or(true) {
        match save_to_cache(repo_path, &explanation, &config) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("⚠️  Could not cache result: {}", e);
            }
        }
    }

    print_result(repo_path, &explanation, &args.format)?;

    Ok(())
}


fn log_info(msg: &str) {
    println!("{} {}", Local::now().format("%H:%M:%S"), msg);
}

fn load_config() -> Result<Config, Box<dyn Error>> {
    let config_path = "repo-explainer.toml";
    let path_buf = PathBuf::from(config_path);
    
    if !path_buf.exists() {
        return Err("Config file not found".into());
    }
    
    let config_str = fs::read_to_string(config_path)?;
    let config: Config = toml::from_str(&config_str)?;
    log_info("✓ Config loaded successfully");
    Ok(config)
}

fn get_cache_path(repo_path: &str, config: &Config) -> PathBuf {
    let cache_dir = config.cache_dir.as_deref().unwrap_or(".cache");
    let _ = fs::create_dir_all(cache_dir);
    
    let filename = format!("{}.json", repo_path.replace("/", "-"));
    let path = PathBuf::from(cache_dir).join(filename);
    path
}

fn load_from_cache(repo_path: &str, config: &Config) -> Result<CacheEntry, Box<dyn Error>> {
    let cache_path = get_cache_path(repo_path, config);
    let cache_str = fs::read_to_string(cache_path)?;
    let entry: CacheEntry = serde_json::from_str(&cache_str)?;
    Ok(entry)
}

fn save_to_cache(repo_path: &str, explanation: &str, config: &Config) -> Result<(), Box<dyn Error>> {
    let entry = CacheEntry {
        repo_path: repo_path.to_string(),
        explanation: explanation.to_string(),
        cached_at: Local::now().to_rfc3339(),
    };
    
    let cache_path = get_cache_path(repo_path, config);
    let json_string = serde_json::to_string_pretty(&entry)?;
    fs::write(cache_path, json_string)?;
    Ok(())
}

async fn fetch_github_readme(client: &reqwest::Client, path: &str, token: &str) -> Result<String, Box<dyn Error>> {
    let url = format!("https://api.github.com/repos/{}/readme", path);
    
    let mut req = client.get(&url).header(USER_AGENT, "repo-explainer");
    
    if token.len() > 0 {
        let auth_header = format!("Bearer {}", token);
        req = req.header(AUTHORIZATION, auth_header);
    }

    let resp = req.send().await?;

    if !resp.status().is_success() {
        return Ok("No README found.".to_string());
    }

    let json: serde_json::Value = resp.json().await?;
    
    match json.get("content") {
        Some(content_value) => {
            match content_value.as_str() {
                Some(encoded_content) => {
                    let cleaned = encoded_content.replace("\n", "");
                    let decoded_bytes = base64::engine::general_purpose::STANDARD.decode(cleaned)?;
                    let decoded_string = String::from_utf8_lossy(&decoded_bytes).to_string();
                    Ok(decoded_string)
                }
                None => Ok("Could not decode README.".to_string())
            }
        }
        None => Ok("Could not decode README.".to_string())
    }
}

async fn fetch_github_languages(client: &reqwest::Client, path: &str, token: &str) -> Result<String, Box<dyn Error>> {
    let url = format!("https://api.github.com/repos/{}/languages", path);
    
    let mut req = client.get(&url).header(USER_AGENT, "repo-explainer");
    
    if token.len() > 0 {
        let auth_header = format!("Bearer {}", token);
        req = req.header(AUTHORIZATION, auth_header);
    }

    let resp = req.send().await?;
    let json: serde_json::Value = resp.json().await?;
    Ok(json.to_string())
}

async fn explain_with_gemini(client: &reqwest::Client, readme: &str, langs: &str, api_key: &str, readme_len: usize) -> Result<String, Box<dyn Error>> {
    let api_url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}", 
        api_key
    );

    let mut readme_copy = String::new();
    for (i, ch) in readme.chars().enumerate() {
        if i >= readme_len {
            break;
        }
        readme_copy.push(ch);
    }

    let prompt = format!(
        r#"Analyze this GitHub repository and provide a structured analysis. Use plain text only - NO markdown formatting or asterisks.

LANGUAGES USED: {}

README CONTENT: {}

Please provide EXACTLY these sections:

1. SUMMARY: Write 2-3 sentences explaining what this project does in simple terms that a non-technical person could understand.

2. INTENT & PURPOSE: What problem is this repository trying to solve? Why does it exist? What is the core mission or goal? Be specific about the target users and use cases.

3. TECH STACK: Break down the technologies into these categories (if applicable):
   - Frontend Technologies: (list only if this has frontend/UI components)
   - Backend Technologies: (list only if this has backend/API/server components)
   - Infrastructure/Deployment: (list only if there are deployment, containerization, or infrastructure tools)
   - Development Tools: (testing frameworks, build tools, linters, etc.)
   If a category doesn't apply to this repo, skip it.

4. ARCHITECTURE: Describe the high-level architecture and design patterns. How are the main components organized? What is the software design pattern (e.g., microservices, monolithic, client-server, plugin-based)? Explain the data flow and component interactions.

5. HIDDEN INSIGHTS: Provide 3-4 truly valuable, non-obvious insights that would genuinely help a developer working with this project. Each insight must include:
   - A specific technical observation that isn't immediately apparent
   - Why it matters (concrete benefits or risks)
   - What it reveals about the project's maturity or design philosophy
   - An actionable implication for developers
   
   Focus on insights like:
   - Unusual dependency choices that indicate specific constraints or optimizations
   - Architectural decisions that solve problems most projects don't have
   - Code patterns that prevent common bugs or enable advanced features
   - Integration points that are more complex than they appear
   - Performance trade-offs that aren't documented
   - Security considerations that go beyond basic practices
   - Maintenance patterns that reduce technical debt in clever ways
   
   Avoid generic observations like "uses async" or "has tests" - dig deeper for insights that would surprise an experienced developer.

6. COMPLEXITY LEVEL: Rate this project as: Beginner-Friendly, Intermediate, or Advanced (and briefly explain why, citing specific technical requirements or concepts).

7. CONTRIBUTION OPPORTUNITIES: Identify 2-3 specific areas where new contributors could add value (e.g., bug fixes, features, documentation). Explain why these are good entry points and what skills they'd require.

Format as plain text with clear section headers. Keep explanations concise but insightful. No markdown, no asterisks, no bold. Focus on quality insights over quantity."#,
        langs, readme_copy
    );

    let request_body = json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }]
    });

    let http_response = client
        .post(&api_url)
        .header(CONTENT_TYPE, "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Network error contacting Gemini: {}", e))?;

    let response_json: serde_json::Value = http_response.json().await?;

    if let Some(err) = response_json.get("error") {
        let err_msg = err.get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Unknown API error");
        return Err(format!("Gemini API error: {}", err_msg).into());
    }

    let text_content = response_json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("Failed to parse Gemini response. Check your API quota or key.")?
        .to_string();

    Ok(text_content)
}

fn print_result(repo_path: &str, explanation: &str, format: &str) -> Result<(), Box<dyn Error>> {
    let bold = "\x1b[1m";
    let cyan = "\x1b[36m";
    let green = "\x1b[32m";
    let yellow = "\x1b[33m";
    let blue = "\x1b[34m";
    let magenta = "\x1b[35m";
    let reset = "\x1b[0m";
    let dim = "\x1b[2m";
    
    if format == "json" {
        let output = json!({
            "repository": repo_path,
            "analysis": explanation,
            "generated_at": Local::now().to_rfc3339()
        });
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!();
        println!("{}═══════════════════════════════════════════════════════════════════════{}", cyan, reset);
        println!("{}  📊 REPOSITORY ANALYSIS{}", bold, reset);
        println!("{}═══════════════════════════════════════════════════════════════════════{}", cyan, reset);
        println!("{}Repository:{} {}", yellow, reset, repo_path);
        println!();
        
        let icons_and_colors = vec![
            ("SUMMARY", "📝", blue),
            ("INTENT & PURPOSE", "🎯", magenta),
            ("TECH STACK", "🛠️ ", green),
            ("ARCHITECTURE", "🏗️ ", cyan),
            ("HIDDEN INSIGHTS", "💡", yellow),
            ("COMPLEXITY LEVEL", "📊", green),
            ("CONTRIBUTION OPPORTUNITIES", "🤝", magenta),
        ];
        
        let mut current_section = "";
        let mut section_content = String::new();
        
        for line in explanation.lines() {
            let trimmed = line.trim();
            
            let is_header = if trimmed.len() > 2 {
                let first_char = trimmed.chars().next().unwrap_or(' ');
                let second_char = trimmed.chars().nth(1).unwrap_or(' ');
                
                if first_char.is_numeric() && second_char == '.' {
                    true
                } else {
                    false
                }
            } else {
                false
            };
            
            if is_header {
                if !current_section.is_empty() && !section_content.is_empty() {
                    print_section(&current_section, &section_content, &icons_and_colors, bold, reset);
                }
                
                current_section = &trimmed[3..];
                section_content.clear();
            } else if !trimmed.is_empty() {
                section_content.push_str(line);
                section_content.push('\n');
            }
        }
        
        if !current_section.is_empty() && !section_content.is_empty() {
            print_section(&current_section, &section_content, &icons_and_colors, bold, reset);
        }
        
        println!();
        println!("{}───────────────────────────────────────────────────────────────────────{}", dim, reset);
        println!("{}✓ Generated at: {}{}", green, Local::now().format("%Y-%m-%d %H:%M:%S"), reset);
        println!("{}═══════════════════════════════════════════════════════════════════════{}", cyan, reset);
        println!();
    }
    Ok(())
}

fn print_section(section_name: &str, content: &str, icons_colors: &Vec<(&str, &str, &str)>, bold: &str, reset: &str) {
    let dim = "\x1b[2m";
    let green = "\x1b[32m";
    let yellow = "\x1b[33m";
    
    let mut icon = "▸";
    let mut color = green;
    
    for (name, ico, col) in icons_colors {
        if section_name.contains(name) {
            icon = ico;
            color = col;
            break;
        }
    }
    
    println!();
    println!("{}{}{} {}{}", color, bold, icon, section_name, reset);
    println!("{}─────────────────────────────────────────────────────────────────────{}", dim, reset);
    
    for line in content.lines() {
        let trimmed = line.trim();
        
        if trimmed.is_empty() {
            continue;
        }
        
        if trimmed.starts_with("  - ") {
            let item = trimmed.trim_start_matches("  - ").trim();
            println!("  {} {}", yellow, item);
            if item.ends_with(':') {
                println!();
            }
        }
        else if line.starts_with("   ") {
            println!("    {}", trimmed);
        }
        else if trimmed.len() > 2 {
            let first_char = trimmed.chars().next().unwrap_or(' ');
            let second_char = trimmed.chars().nth(1).unwrap_or(' ');
            
            if first_char.is_numeric() && second_char == '.' {
                let item = &trimmed[3..];
                println!("  {} {}", yellow, item);
                if item.ends_with(':') {
                    println!();
                }
            } else {
                println!("  {}", trimmed);
                if trimmed.ends_with('.') {
                    println!();
                }
            }
        }
        else {
            println!("  {}", trimmed);
            if trimmed.ends_with('.') {
                println!();
            }
        }
    }
}