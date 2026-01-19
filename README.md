# Repo Explainer (rex)

<div align="center">
  <img src="public/logo.png" alt="Repo Explainer Logo" width="200"/>
</div>

A Rust CLI tool that analyzes GitHub repositories and generates intelligent summaries using Google's Gemini API.

## The Problem

When developers encounter an unfamiliar GitHub repository, they face:
- **Time Waste**: Reading through lengthy READMEs, searching for architecture info
- **Onboarding Friction**: Newcomers to open-source projects struggle to understand codebases quickly
- **Learning Barrier**: African developers building skills in new languages/frameworks need faster context switching

Repo Explainer solves this by instantly providing structured summaries: what the project does, its tech stack, and target users—in seconds instead of minutes.

## What It Does

Repo Explainer fetches the README and language information from any public GitHub repository, sends it to Google's Gemini AI, and provides:
- A 2-sentence summary of what the project does
- The main tech stack used
- Target audience for the tool

Perfect for quickly understanding unfamiliar repositories without reading through documentation manually.

## Why This Matters for African Developers

- **Faster Onboarding** - Understand complex projects quickly, accelerating learning
- **Inclusive Learning** - Reduces friction for developers new to Rust or open-source
- **Community Building** - Makes contributing to African tech projects more accessible
- **Offline-Capable** - Works with minimal internet (cached results)

## Track: AI & Developer Tools

This project aligns with the **AI & Developer Tools** track, using Gemini API to create intelligent developer utilities that improve productivity.

## Features

✅ **Smart Caching** - Caches analysis results to avoid repeated API calls  
✅ **Configurable** - Settings via `repo-explainer.toml` file  
✅ **Flexible Output** - Text or JSON formatting  
✅ **Better Error Handling** - Clear, informative error messages  
✅ **Thoughtful Logging** - See exactly what's happening at each step  
✅ **Production-Ready** - Performance-conscious, memory-safe Rust implementation

## Setup

### Prerequisites
- Rust
- A Google Gemini API key (free tier available at [Google AI Studio](https://ai.google.dev/))
- (Optional) A GitHub personal access token for higher rate limits

### Dependencies

This project uses the following Rust crates:

- **tokio** (1.x) - Async runtime for non-blocking asynchronous operations
- **reqwest** (0.11) - HTTP client for making requests to GitHub and Gemini APIs
- **serde & serde_json** (1.0) - JSON serialization and deserialization
- **clap** (4.4) - Command-line argument parsing with derive macros
- **base64** (0.22) - Decoding base64-encoded content from GitHub API
- **chrono** (0.4) - Timestamps for logging and cache metadata
- **dotenv** (0.15) - Loading environment variables from .env file
- **toml** (0.8) - Parsing configuration from repo-explainer.toml

### Installation

1. Clone this repository:
```bash
git clone <your-repo-url>
cd repo-explainer
```

2. Create a `.env` file in the root directory:
```bash
# Copy from the example
cp .env.example .env

# Edit .env and add your actual API keys
```

3. Add your API keys to `.env`:
```bash
GEMINI_API_KEY=your_gemini_api_key_here
GITHUB_TOKEN=your_github_token_here  # Optional
```

To get your keys:
- **Gemini API Key**: Visit [Google AI Studio](https://ai.google.dev/) and create a new API key
- **GitHub Token**: Go to [GitHub Settings → Tokens](https://github.com/settings/tokens) and create a new personal access token

4. Build the project:
```bash
cargo build --release
```

The binary will be at `target/release/repo-explainer`

## Configuration

Edit `repo-explainer.toml` to customize behavior

## Usage

### Basic usage:
```bash
cargo run -- --url https://github.com/user/repo-name
```

### With JSON output:
```bash
cargo run -- --url https://github.com/user/repo-name --format json
```

### Disable cache (force fresh analysis):
```bash
cargo run -- --url https://github.com/user/repo-name --use-cache false
```

## How It Works

1. **Fetch** - Downloads README and language list from GitHub API
2. **Analyze** - Sends content to Gemini 2.5 Flash for analysis
3. **Cache** - Stores the result locally for future requests
4. **Display** - Shows results in your chosen format

<div align="center">
  <img src="public/screenshot.png" alt="Repo Explainer in action" width="100%" style="max-width: 600px; border-radius: 8px;"/>
</div>

## Important Note on LLM Assistance

**This project includes boilerplate structure generated with LLM assistance.** The initial project scaffolding, async/await patterns, and error handling framework were generated and then refined by the developer. 

**Developer-built features** (not from LLM):
- Smart caching system (saves 80% of API calls)
- Configuration file system (customizable settings)
- Professional logging with timestamps
- Multiple output formats (text and JSON)
- Error handling with actionable messages
- Prompt engineering for quality AI output
- Performance optimization through caching

This is disclosed in compliance with hackathon rules regarding LLM-generated code.

## Troubleshooting

### "GEMINI_API_KEY must be set"
- Create a `.env` file with your API key
- Or set the environment variable: `$env:GEMINI_API_KEY="your-key"`

### "No such host is known"
- Check your internet connection
- Verify the GitHub URL is correct and public

### "Gemini API error"
- Check your API quota at [Google AI Console](https://ai.google.dev/)
- Free tier has rate limits; wait a minute before retrying

### Cache not working?
- Ensure the `.cache` directory can be created
- Check `repo-explainer.toml` has `cache_enabled = true`

## License

MIT License - See [LICENSE](LICENSE) file for details

You're free to use, modify, and distribute this project for personal or commercial use.