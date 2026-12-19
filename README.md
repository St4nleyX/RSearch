# RSearch

A portable, single-binary metasearch and page-reader CLI (`rsearch`) built for AI agents and shell workflows, powered directly by [RustXNG](https://github.com/RustXNG/RustXNG) (`v0.70.1`).

## Features

- **Zero-daemon single binary:** Copy `target/release/rsearch` anywhere on your `PATH` (e.g. `~/.local/bin/rsearch`) and run one-shot searches without running a background server.
- **RustXNG profiles (`--profile`):**
  - `standard` (default): 35 keyless public JSON/Atom/MediaWiki APIs (Wikipedia, Wikidata, Hacker News, GitHub, Stack Overflow, MDN, arXiv, Crossref, Semantic Scholar, Europe PMC, crates.io, npm, Packagist, Mwmbl, Wiby, etc.).
  - `full`: adds HTML-scraping web providers (DuckDuckGo, Brave, Bing, etc.) plus opt-in `EXA_API_KEY` search. Check provider terms before use.
  - `clean`: local prebuilt Tantivy / Wikipedia dump indexes only.
- **Agent-ready output (`--format md|json|jsonl`):** Clean Markdown by default, structured JSON, or line-delimited JSONL for `jq` pipelines. Logs and notices go to `stderr` so `stdout` stays clean.
- **Safe page reader (`fetch` / `read`):** SSRF-protected fetching (rejects loopback/private IPs and unvalidated redirects), RFC 9309 `robots.txt` compliance, HTML-to-Markdown extraction, PDF text fallback (via `pdftotext` when installed), `--offset` / `--max-chars` paging, `--query` passage selection, and optional `--records` extraction.

## Build & Install

### Homebrew (macOS / Linux)

```bash
brew install St4nleyX/tap/rsearch
```

Or download prebuilt single-binary archives from [GitHub Releases](https://github.com/St4nleyX/RSearch/releases/latest) (`aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`), or build from source:

```bash
cargo build --release
cp target/release/rsearch ~/.local/bin/rsearch
```

## Agent Skill (`SKILL.md`)

This repository includes a portable [SKILL.md](SKILL.md) following the Agent Skills specification so coding agents (such as `pi` or other Agent Skills-compatible tools) know when to pick `--categories it` / `--categories science` vs `--profile full`, how to use `--max-chars` / `--offset`, and how to handle untrusted web output.

```bash
# For pi (if installed via Homebrew):
mkdir -p ~/.pi/agent/skills/rsearch
cp "$(brew --prefix rsearch)/share/rsearch/SKILL.md" ~/.pi/agent/skills/rsearch/SKILL.md

# Or from a local checkout (or generic ~/.agents/skills/rsearch):
mkdir -p ~/.pi/agent/skills/rsearch
cp SKILL.md ~/.pi/agent/skills/rsearch/SKILL.md
```

## Usage

### Metasearch

```bash
# Default Markdown output (standard profile)
rsearch search "rust tokio runtime" -n 5

# Structured JSON for AI agents
rsearch search "rust tokio runtime" -n 5 --format json

# Target specific engines or categories
rsearch search "async trait" --engines github,stackoverflow,crates.io --format jsonl
rsearch search "rust" --categories it --time-range month -n 5

# Enforce total stdout budget and optionally fetch raw page text
rsearch search "tokio spawn" -n 5 --max-chars 4000
rsearch search "tokio spawn" -n 3 --raw-content --format json

# Use the full profile (includes HTML web providers)
rsearch --profile full -q search "latest rust release" -n 5
```

### Page Reader (`fetch` / `read`)

```bash
# Extract main content as Markdown
rsearch fetch https://example.com --max-chars 8000

# Paginate long pages with --offset
rsearch fetch https://docs.rs/tokio/latest/tokio/ --offset 8000 --max-chars 8000

# Extract up to 3 relevant passages matching a query + JSON output
rsearch fetch https://example.com --query "domain examples" --format json

# Extract structured records (JSON-LD, tables, definition lists)
rsearch fetch https://example.com --records --format json
```

### Engine Discovery & Health Probe

```bash
# List active engines for a profile
rsearch engines
rsearch --profile full -q engines --category general

# Probe upstream engine health and latency
rsearch probe --timeout 3 --format json
```

## Exit Codes

- `0`: Success
- `1`: Runtime, network, SSRF, `robots.txt`, or extraction error
- `2`: Invalid CLI arguments or validation error

## Upstream Alignment & Automation

- **CI (`.github/workflows/ci.yml`):** Runs git integrity/hygiene checks (`scripts/git-audit.sh`), `gitleaks` secret history scanning, `rustsec/audit-check` dependency advisory scanning, `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo check --release --locked` on Ubuntu and macOS.
- **Upstream Sync (`.github/workflows/sync-rustxng.yml`):** Runs daily (and on manual `workflow_dispatch`) to check `RustXNG/RustXNG` for a newer release tag. When a new tag is published, it updates `Cargo.toml`/`Cargo.lock`/`README.md`/`NOTICE`, verifies `scripts/git-audit.sh`, tests, and clippy, and opens a PR (or a draft PR with failure logs if upstream API changes need manual adjustments).
- **Releases (`.github/workflows/release.yml`):** Autoruns on every push to `main` (and `v*` tags or manual dispatch), gated by an `audit` job (`scripts/git-audit.sh`, `gitleaks`, `rustsec/audit-check`, `cargo test --locked`, `clippy`). When the audit gate passes, it builds and publishes `.tar.gz` + `.sha256` single-binary archives for macOS (`aarch64-apple-darwin`) and Linux (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`).

## Provider Terms Notice

The `AGPL-3.0-or-later` license applies strictly to this software's source code and binaries — it does **not** grant permission to scrape, store, cache, or redistribute content or search results from external providers. In particular, `--profile full` enables HTML-scraping providers whose terms of service may restrict automated access. Users and operators are solely responsible for reviewing and complying with each upstream provider's terms and API policies.

## License & Attribution

Licensed under **AGPL-3.0-or-later** — see [LICENSE](LICENSE) and [NOTICE](NOTICE).

Derived from [RustXNG](https://github.com/RustXNG/RustXNG) and [SearXNG](https://github.com/searxng/searxng). Invoking the compiled `rsearch` binary as a standalone CLI subprocess from an MIT, Apache-2.0, or proprietary tool or AI agent keeps the calling tool under its own license.
