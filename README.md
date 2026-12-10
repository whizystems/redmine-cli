# rdm - Redmine CLI

An agent-first Redmine CLI with markdown-optimized output.

## Features

- **Markdown-first output** - Default format optimized for LLM/agent consumption
- **JSON envelope format** - Structured output for programmatic pipelines with `--format json`
- **Full CRUD operations** - Issues, time entries, and projects
- **Multiple profiles** - Manage credentials for different Redmine instances
- **Activity caching** - 24-hour TTL cache for time entry activities
- **Standardized exit codes** - Predictable error handling for scripts
- **Cross-platform binaries** - macOS, Linux, and Windows
- **Installable agent skill** - Includes a reusable `redmine-cli-workflows` skill for agent-driven Redmine tasks

## Installation

### macOS / Linux (Homebrew)

```bash
brew tap whizystems/tap
brew install rdm
```

### Windows (Scoop)

```powershell
scoop bucket add whizystems https://github.com/whizystems/scoop-bucket
scoop install rdm
```

### Manual Download

Download the latest release from [GitHub Releases](https://github.com/whizystems/redmine-cli/releases):

```bash
# macOS (Apple Silicon)
curl -LO https://github.com/whizystems/redmine-cli/releases/latest/download/rdm-aarch64-apple-darwin.tar.gz
tar -xzf rdm-aarch64-apple-darwin.tar.gz
sudo mv rdm /usr/local/bin/

# macOS (Intel)
curl -LO https://github.com/whizystems/redmine-cli/releases/latest/download/rdm-x86_64-apple-darwin.tar.gz
tar -xzf rdm-x86_64-apple-darwin.tar.gz
sudo mv rdm /usr/local/bin/

# Linux
curl -LO https://github.com/whizystems/redmine-cli/releases/latest/download/rdm-x86_64-unknown-linux-gnu.tar.gz
tar -xzf rdm-x86_64-unknown-linux-gnu.tar.gz
sudo mv rdm /usr/local/bin/

# Linux (no sudo — user-scoped install)
# ~/.local/bin is on PATH by default on most modern distributions
mkdir -p ~/.local/bin
mv rdm ~/.local/bin/
```

### From Source

```bash
# Clone the repository
git clone https://github.com/whizystems/redmine-cli.git
cd redmine-cli

# Install with cargo
cargo install --path .
```

## Agent Skill

This repository also includes the `redmine-cli-workflows` skill for agent environments that support installable skills.

Install it with:

```bash
npx skills add https://github.com/whizystems/redmine-cli/ --skill redmine-cli-workflows
```

The skill helps agents choose the right `rdm` commands for common Redmine workflows such as connectivity checks, issue lookup and updates, time logging, reporting, and custom-field handling.

## MCP Server

`rdm mcp` runs an [MCP](https://modelcontextprotocol.io) server over stdio, so MCP clients without a shell (Claude Desktop / Cowork) can use Redmine too. Every command is exposed as a tool (`issue_list`, `issue_update`, `time_create`, `issue_relation_add`, ...) with the same flags as the CLI. Profile/config management is not exposed. Each tool accepts an optional `format` (`markdown` default, or `json`).

Credentials resolve exactly like the CLI: `--url`/`--api-key`, `--profile`/`REDMINE_PROFILE`, `REDMINE_URL`/`REDMINE_API_KEY`, or the active profile (`rdm profile add ...`). They are fixed for the server process, so run one `rdm mcp --profile <name>` server per instance.

### Claude Desktop / Cowork

Add to `claude_desktop_config.json` (Settings → Developer → Edit Config), then restart Claude:

```json
{
  "mcpServers": {
    "redmine": {
      "command": "rdm",
      "args": ["mcp"],
      "env": {
        "REDMINE_URL": "https://redmine.example.com",
        "REDMINE_API_KEY": "your-api-key"
      }
    }
  }
}
```

Omit `env` to use the active `rdm` profile. If `rdm` isn't found, use the full path (e.g. `C:\\Users\\<you>\\scoop\\shims\\rdm.exe` or `/opt/homebrew/bin/rdm`).

### Claude Code

```bash
claude mcp add redmine -- rdm mcp
```

## Quick Start

### 1. Set up credentials

**Option A: Environment variables**

```bash
export REDMINE_URL=https://redmine.example.com
export REDMINE_API_KEY=your-api-key
```

**Option B: Create a profile**

```bash
rdm profile add --name work --url https://redmine.example.com
# Prompts for the API key (hidden input). Non-interactive alternatives:
#   with REDMINE_API_KEY already set (e.g. by a secret manager): rdm profile add --name work --url ...
#   your-secret-source | rdm profile add --name work --url ... --api-key-stdin
# Avoid --api-key <key>: it lands in shell history and the process list.
```

### 2. Test the connection

```bash
rdm ping
```

### 3. View your user info

```bash
rdm me
```

### 4. List your open issues

```bash
rdm issue list --assigned-to me --status open
```

### 5. Log time

```bash
rdm time create --issue 123 --hours 2.5 --activity Development --comment "Implemented feature X"
```

## Commands Reference

### General

| Command | Description |
|---------|-------------|
| `rdm ping` | Check connection and authentication |
| `rdm me` | Show current user information |
| `rdm config` | Show current configuration |

### Profile Management

| Command | Description |
|---------|-------------|
| `rdm profile add` | Add a new profile |
| `rdm profile set` | Change an existing profile's settings (e.g. `--text-formatting`) |
| `rdm profile use <name>` | Set the active profile |
| `rdm profile list` | List all profiles |
| `rdm profile delete` | Delete a profile |

### Projects

| Command | Description |
|---------|-------------|
| `rdm project list` | List projects |
| `rdm project get` | Get project details |

`rdm project get` shows the project's custom fields (a `### Custom Fields` table in markdown, `custom_fields: [{id, name, value}]` in JSON; omitted when the project has none). `rdm project list -f json` carries `custom_fields` per project too.

**Project get options:**
- `--include <names>` - Embed project-scoped data, comma-separated or repeatable: `trackers`, `issue_custom_fields`, `issue_categories`, `time_entry_activities`, `enabled_modules`. Each appears in JSON `data` as `[{id, name}]` and as a table in markdown. Unknown names exit with code 2.

**Project list filters:**
- `--cf <id>=<value>` - Filter by project custom field (repeatable; the field must be marked "Used as a filter", Redmine 4.1+)

### Issues

| Command | Description |
|---------|-------------|
| `rdm issue list` | List issues with filters |
| `rdm issue get` | Get issue details |
| `rdm issue create` | Create a new issue |
| `rdm issue update` | Update an existing issue |
| `rdm issue relation list --id <id>` | List an issue's relations |
| `rdm issue relation add --id <id> --to <id> --type <type> [--delay <days>]` | Add a relation |
| `rdm issue relation remove --relation-id <id>` | Remove a relation |

**Issue list filters:**
- `--id <id>` - Only these issues (repeatable or comma-separated; closed issues included unless `--status`/`--query-id` is given)
- `--parent <id>` - Only direct subtasks of this issue (add `--status '*'` to include closed ones)
- `--project <id>` - Filter by project
- `--status <open|closed|*|id>` - Filter by status
- `--assigned-to <me|id>` - Filter by assignee
- `--author <me|id>` - Filter by author
- `--tracker <id>` - Filter by tracker
- `--version <id|name>` - Filter by target version (repeatable or comma-separated; names resolve within `--project`)
- `--subject <text>` - Filter by exact subject match
- `--search <text>` - Search issues by text (subject/description)
- `--query-id <id>` - Run a saved query (see `rdm query list`); add `--project` for a project-scoped query
- `--cf <id>=<value>` - Filter by custom field (repeatable)
- `--updated-since <timestamp|date>` - Only issues updated at/after this time (ISO 8601, e.g. `2026-12-02T10:00:00Z`, or `YYYY-MM-DD`)
- `--created-since <timestamp|date>` - Only issues created at/after this time
- `--closed-since <timestamp|date>` - Only issues closed at/after this time (add `--status closed` or `--status '*'`)
- `--watcher <me|id>` - Filter by watcher
- `--sort <field[:desc]>` - Sort order, comma-separated for several keys (e.g. `updated_on:desc`)
- `--include-relations` - Embed each issue's `relations` in the output

Poll for changes in one small request:

```bash
rdm issue list --assigned-to me --status "*" --updated-since 2026-12-02T10:00:00Z --sort updated_on:desc --format json
```

### Relations and parent issues

`issue get` and `issue list` JSON carry `closed_on` (`null` while the issue is open); `issue get` shows it as "Closed".

`rdm issue get` includes the issue's `parent` (`{id}`, when set) and `relations` (`[{id, issue_id, issue_to_id, relation_type, delay}]`, Redmine's shape). `issue list` always carries `parent`; add `--include-relations` for `relations`.

Relation types: `relates`, `duplicates`, `duplicated`, `blocks`, `blocked`, `precedes`, `follows`, `copied_to`, `copied_from`. `--delay` applies to `precedes`/`follows`.

Set a parent with `rdm issue create --parent <id>` or `rdm issue update --id <id> --parent <id>`; clear it with `--parent none`.
Unassign an issue with `rdm issue update --id <id> --assigned-to none`.
Set or clear dates with `rdm issue update --id <id> --start-date <YYYY-MM-DD|none> --due-date <YYYY-MM-DD|none>`.
List an epic's subtasks with `rdm issue list --parent <id> --status '*'`.

### Saved Queries

| Command | Description |
|---------|-------------|
| `rdm query list` | List saved issue queries |
| `rdm query list --type time` | List saved time-entry queries |

Run a saved query via `--query-id` on `issue list` or `time list`. Project-scoped queries also require `--project <id>` (Redmine resolves the query against the project in the URL path).

### Versions

| Command | Description |
|---------|-------------|
| `rdm version list --project <id>` | List a project's versions (target versions / milestones), including shared ones |

Set an issue's target version with `rdm issue update --id <id> --version <id|name>` (names resolve within the issue's project).

### Statuses, Trackers and Priorities

| Command | Description |
|---------|-------------|
| `rdm status list` | List issue statuses (`id`, `name`, `is_closed`) |
| `rdm tracker list` | List trackers (`id`, `name`, `default_status`) |
| `rdm priority list` | List issue priorities (`id`, `name`, `is_default`) |

Use these to turn the numeric IDs in issue journal details (e.g. `status_id: 5 → 25`) into names, including statuses no issue currently has. JSON output is Redmine's shape under `data` (`issue_statuses`, `trackers`, `issue_priorities`). Read-only; any authenticated user can call them.

### Time Entries

| Command | Description |
|---------|-------------|
| `rdm time list` | List time entries |
| `rdm time get` | Get time entry details |
| `rdm time create` | Create a time entry |
| `rdm time update` | Update a time entry |
| `rdm time delete` | Delete a time entry |
| `rdm time activities list` | List available activities |

**Time list filters:**
- `--project <id>` - Filter by project
- `--issue <id>` - Filter by issue
- `--user <me|id>` - Filter by user
- `--from <YYYY-MM-DD>` - Filter from date
- `--to <YYYY-MM-DD>` - Filter to date
- `--query-id <id>` - Run a saved time-entry query (see `rdm query list --type time`); add `--project` for a project-scoped query
- `--cf <id>=<value>` - Filter by custom field (repeatable)
- `--group-by <field>` - Group results by: `user`, `project`, `activity`, `issue`, `spent_on`, or `cf_<id>`. Fetches every matching entry (ignores `--limit`/`--offset`); fails if more than 10,000 match, so narrow with `--from`/`--to`

### Users

| Command | Description |
|---------|-------------|
| `rdm user list` | List users |

**User list filters:**
- `--status <active|registered|locked>` - Filter by status

## Configuration

### Environment Variables

| Variable | Description |
|----------|-------------|
| `REDMINE_URL` | Redmine server URL |
| `REDMINE_API_KEY` | Your Redmine API key |

### Profiles

Profiles are stored in the configuration file and allow managing multiple Redmine instances:

```bash
# Add profiles
rdm profile add --name work --url https://work.redmine.com          # prompts for the key
rdm profile add --name personal --url https://personal.redmine.com  # prompts for the key

# Switch between profiles
rdm profile use personal

# List profiles
rdm profile list

# Use a profile for one command, without changing the active profile
rdm --profile work issue list
REDMINE_PROFILE=work rdm issue list
```

#### Text formatting

Redmine renders descriptions and notes with an instance-wide text formatting setting (Administration > Settings > General) that its API does not expose. Record it on the profile so `rdm config` can tell scripts and agents which markup to write:

```bash
rdm profile add --name work --url https://work.redmine.com --text-formatting common_mark
rdm profile set --name work --text-formatting textile   # textile | markdown | common_mark
rdm profile set --name work --unset-text-formatting
rdm config --format json                                 # data.text_formatting, null when unset
```

It is a plain stored value, never auto-detected: update it if the admin changes the setting. It applies only when the URL comes from the profile: with `--url` or `REDMINE_URL` pointing elsewhere it is `null`, even if the API key comes from a profile.

### Configuration Precedence

1. CLI flags (`--url`, `--api-key`)
2. Selected profile (`--profile <name>`, `REDMINE_PROFILE`)
3. Environment variables (`REDMINE_URL`, `REDMINE_API_KEY`)
4. Config file (active profile)

URL and API key resolve independently, e.g. `--url` with `--profile work` uses the given URL and `work`'s API key. An unknown `--profile` name is an error.

The config file lives in the platform config directory; set `RDM_CONFIG_DIR` to use a different directory.

## Output Formats

### Markdown (default)

The default output format is markdown, optimized for readability and LLM consumption:

```bash
$ rdm issue get --id 123
```

```markdown
## Issue #123

| Field | Value |
|-------|-------|
| Subject | Fix login bug |
| Project | Backend |
| Status | In Progress |
| Priority | High |
| Assignee | John Doe |
```

### JSON (`--format json`)

Use the `--format json` flag for structured output:

```bash
$ rdm issue get --id 123 --format json
```

```json
{
  "ok": true,
  "data": {
    "id": 123,
    "subject": "Fix login bug",
    "project": { "id": 1, "name": "Backend" },
    "status": { "id": 2, "name": "In Progress" },
    "priority": { "id": 3, "name": "High" }
  },
  "meta": {}
}
```

For list operations, the envelope includes pagination metadata:

```json
{
  "ok": true,
  "data": { "issues": [...] },
  "meta": {
    "total_count": 150,
    "limit": 25,
    "offset": 0,
    "next_offset": 25
  }
}
```

Error responses follow the same envelope structure:

```json
{
  "ok": false,
  "error": {
    "code": "NOT_FOUND",
    "message": "Not found: Issue #999"
  },
  "meta": {}
}
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 2 | Validation/argument error |
| 3 | Authentication/configuration error |
| 4 | Resource not found |
| 5 | API/server/network error |

## Examples

### List my open issues assigned to me

```bash
rdm issue list --assigned-to me --status open
```

### List specific issues by ID

```bash
# Follow a fixed set of issues, whatever their assignee/author/project.
# Repeatable or comma-separated; closed issues are included unless --status or
# --query-id is given (a saved query applies its own status filter).
rdm issue list --id 1,2,3
```

### List issues in a specific project

```bash
rdm issue list --project backend --status "*"
```

### Create an issue

```bash
rdm issue create \
  --project 1 \
  --subject "Implement user authentication" \
  --description "Add OAuth2 support" \
  --tracker 1 \
  --priority 2 \
  --assigned-to 5
```

### Create an issue with custom fields

```bash
rdm issue create \
  --project 1 \
  --subject "High priority task" \
  --cf 5=urgent \
  --cf 6=backend
```

### Update an issue

```bash
rdm issue update --id 123 --status 3 --done-ratio 50 --notes "Halfway done"

# Change tracker (must be enabled for the issue's project)
rdm issue update --id 123 --tracker 2
```

### Update an issue with custom fields

```bash
rdm issue update --id 123 --cf 5=normal --cf 7="Q2 2024"
```

### Log time to an issue

```bash
rdm time create --issue 123 --hours 2.5 --activity Development
```

### Log time to a project (no issue)

```bash
rdm time create --project 1 --hours 1.0 --activity Meeting --comment "Sprint planning"
```

### List time entries for a date range

```bash
rdm time list --user me --from 2024-01-01 --to 2024-01-31
```

### List time entries grouped by project

```bash
rdm time list --user me --from 2024-01-01 --to 2024-01-31 --group-by project
```

### Search issues by text

```bash
rdm issue list --search "authentication error" --project backend
```

### Run a saved query

```bash
# List available queries
rdm query list
rdm query list --type time

# Run a global saved query
rdm issue list --query-id 40

# Run a project-scoped saved query (requires --project)
rdm issue list --query-id 5 --project 10
rdm time list --query-id 112 --project 113
```

### Filter issues by target version

```bash
# Find version IDs and names
rdm version list --project backend

# By name or ID (repeatable or comma-separated)
rdm issue list --project backend --version "Milestone 1,Milestone 2" --status '*'
rdm issue list --version 116 --version 117

# Move an issue to a version
rdm issue update --id 123 --version "Milestone 2"
```

### Filter issues by custom field

```bash
rdm issue list --project backend --cf 5=urgent --cf 6=backend
```

### List users

```bash
rdm user list --status active
```

### Use in shell scripts

```bash
#!/bin/bash
set -e

# Check connection
rdm ping --format json | jq -e '.ok' > /dev/null

# Get issue and extract status
STATUS=$(rdm issue get --id 123 --format json | jq -r '.data.status.name')
echo "Issue status: $STATUS"
```

### Dry run mode

Preview a write request without sending it:

```bash
rdm issue create --project 1 --subject "Test" --dry-run
```

A completed dry run exits `0`. Markdown prints `DRY RUN: POST /issues.json (no request sent)` followed by the request body; `--format json` returns a success envelope whose `data` has the fields `dry_run` (always `true`), `method`, `path` and `body` (omitted for DELETE), for example:

```json
{
  "ok": true,
  "data": {
    "dry_run": true,
    "method": "POST",
    "path": "/issues.json",
    "body": { "issue": { "project_id": 1, "subject": "Test" } }
  },
  "meta": {}
}
```

`get` and attachment commands refuse `--dry-run` with a validation error (exit `2`).

### Debug mode

Enable debug logging to stderr:

```bash
rdm --debug issue list
```

## Building from Source

### Prerequisites

- Rust 1.70 or later

### Build

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

The binary will be at `target/release/rdm` (or `target/release/rdm.exe` on Windows).

### Run Tests

```bash
cargo test
```

### Cross-compilation Targets

The project is configured for:

- `x86_64-unknown-linux-musl` - Linux static binary
- `x86_64-pc-windows-msvc` - Windows binary

## License

MIT
