---
name: redmine-cli-workflows
description: Use this skill when a task requires operational access to Redmine through the local `rdm` CLI, such as checking connectivity, reviewing, creating, closing or updating issues, reading issue history and comments, attaching or downloading files, logging time or filling a timesheet, summarizing hours per project or month, activity summaries over a period, milestones, subtasks and relations, resolving project, user, status, tracker or priority IDs, or working with Redmine custom fields, even if the user does not explicitly mention Redmine or the CLI.
---

# Redmine CLI Workflows

Use `rdm` when the user needs Redmine operations and the local CLI is available.

## Overview

Default approach:

1. Verify `rdm` exists and auth is usable.
2. Discover IDs and valid values before mutating. Most write flags take numeric IDs, not names (see [Look up IDs](#look-up-ids)).
3. Use `--format json` when the result will drive follow-up decisions.
4. Check `meta.next_offset` on lists: results stop at `--limit` (default 25) and the rest is silently missing (see [Pagination](#pagination)).
5. Prefer readback after mutations when confirmation matters.

Fast checks:

```bash
rdm --version
rdm --help
rdm ping
rdm me
```

On PowerShell, if the binary may be missing:

```powershell
Get-Command rdm
```

If `rdm` is unavailable, stop and say so unless the user explicitly wants install help.

## When to Use

Use this skill when the user needs any of these:

- confirm Redmine connectivity or auth
- inspect current user or active config
- list, get, create, update, or close issues; read an issue's comments and change history
- list, upload, or download issue attachments
- filter or set an issue's target version (milestone), or list a project's versions
- read, add, or remove issue relations (blocks, precedes, relates, ...), or set/clear a parent issue
- list, get, create, update, delete, or group time entries
- run saved (custom) queries for issues or time entries
- resolve project or user IDs before a write
- work with custom-field filters or values

Do not rely on this skill alone when:

- the local binary behavior differs from the skill
- the user asks for a flag or subcommand not covered here
- exact JSON field names matter and you have not inspected live output yet

Then verify with local help:

```bash
rdm --help
rdm issue --help
rdm time --help
```

## Quick Reference

Core command groups:

- General: `ping`, `me`, `config`
- Profiles: `profile add`, `profile set`, `profile use`, `profile list`, `profile delete`
- Projects: `project list`, `project get`
- Issues: `issue list`, `issue get`, `issue create`, `issue update`
- Attachments: `issue attachment list`, `issue attachment upload`, `issue attachment download`
- Relations: `issue relation list`, `issue relation add`, `issue relation remove`
- Time: `time list`, `time get`, `time create`, `time update`, `time delete`, `time activities list`
- Queries: `query list` (add `--type time` for time-entry queries)
- Versions: `version list --project <id>`
- Users: `user list`, `user me`
- Lookups: `status list` (with `is_closed`), `tracker list`, `priority list`
- MCP server: `rdm mcp` (stdio; exposes the same commands as tools, minus profile/config)

Configuration precedence:

1. `--url`, `--api-key`
2. `--profile <name>`, `REDMINE_PROFILE` (one command only; active profile unchanged)
3. `REDMINE_URL`, `REDMINE_API_KEY`
4. active profile in config

To read from another instance, prefer `rdm --profile <name> ...` over `profile use`, which changes shared state.

The default output is compact Markdown, fine for reading and summarizing. Use `--format json` for selection, branching, pagination, or pipelines. This is the CLI's output format only; it says nothing about the markup Redmine renders in issue text (see [Text Formatting](#text-formatting)).

```bash
rdm issue get --id 123
rdm issue get --id 123 --format json
```

JSON responses use `ok`, `data`, and `meta`. Errors use `error`.

### Pagination

`issue list`, `time list`, `project list` and `user list` return one page: `--limit` defaults to 25 and Redmine caps it at 100. JSON `meta` has `total_count`, `limit`, `offset`, and `next_offset` (present only when more pages exist). Whenever the answer depends on the full set (counts, totals, "all my open issues", a month of hours), loop with `--limit 100 --offset <next_offset>` until `next_offset` is absent. Say so if you stop early, rather than presenting a partial list as complete.

### Look up IDs

`issue create` takes numeric IDs for `--project`, `--tracker`, `--status`, `--priority` and `--assigned-to`; `issue update` takes IDs for `--status`, `--tracker` and `--priority`. Resolve names first:

```bash
rdm status list        # id, name, is_closed (which statuses count as closed)
rdm tracker list       # id, name, default status
rdm priority list      # id, name, is_default
rdm project get --identifier backend   # project id from its slug
rdm user list --status active          # user ids (may need admin; otherwise read ids from existing issues)
```

Status, tracker and priority IDs are instance-specific. Look them up every session rather than assuming `5 = Closed`.

## Common Workflows

### Verify setup

```bash
rdm ping
rdm me
rdm config
```

### Configure a profile

```bash
# Prompts for the API key. Non-interactive: set REDMINE_API_KEY or pipe it with --api-key-stdin.
# Never pass --api-key <key> on the command line (shell history, process list).
rdm profile add --name work --url https://redmine.example.com
rdm profile use work
rdm ping
```

### Find projects and users

```bash
rdm project list
rdm project get --id 1
rdm project get --identifier backend
rdm project get --id 1 --include trackers,issue_custom_fields   # what the project accepts
# also: issue_categories, time_entry_activities, enabled_modules
rdm project list --cf 7=1 -f json   # filter by a project custom field

rdm user list --status active
rdm user me
```

### Find issues

Exact or filter-based issue lookup:

```bash
rdm issue list --assigned-to me --status open
rdm issue list --project backend --subject "Authentication error"
rdm issue list --project backend --cf 5=urgent --cf 6=backend
rdm issue list --id 120,123,140                # specific issues (closed ones included)
rdm issue list --parent 100 --status '*'       # direct subtasks of a parent issue
rdm issue list --assigned-to me --status closed --closed-since 2026-12-01
```

`issue list` returns open issues only unless you pass `--status closed`, `--status '*'`, or `--id`.

### Read an issue's history

`rdm issue get --id 123` already includes comments and change history (`journals`), attachments, and relations; there is no separate include flag. Each journal has `user`, `created_on`, `notes` (empty for pure field changes), and `details: [{property, name, old_value, new_value}]`. Details carry raw IDs (`status_id: 1 → 2`); translate them with `status list`, `tracker list`, `priority list` instead of printing bare numbers.

Text search:

```bash
rdm issue list --project backend --search "authentication error"
```

Important: `--search` uses the search endpoint. In the current CLI it composes with `--project`, `--limit`, and `--offset`, but not the other issue-list filters. Do not assume `--status`, `--assigned-to`, `--author`, `--tracker`, `--subject`, or `--cf` still apply when `--search` is present. `--updated-since`, `--created-since`, `--watcher`, and `--sort` are rejected with `--search`.

### Poll for changes

Ask only for what changed since the last poll instead of paging the whole scope:

```bash
rdm issue list --assigned-to me --status '*' --updated-since 2026-12-02T10:00:00Z --sort updated_on:desc --format json
rdm issue list --watcher me --status '*' --updated-since 2026-12-02 --format json
```

- `--updated-since` / `--created-since` take an ISO 8601 timestamp with timezone (normalized to UTC) or a `YYYY-MM-DD` date. Anything else is a `VALIDATION_ERROR`.
- `--watcher <me|id>` returns issues the user watches (whether or not they are also assignee or author), so it catches watched-only issues that `--assigned-to`/`--author` miss.
- `--sort field[:desc]`, comma-separated for several keys (e.g. `updated_on:desc,id`).
- Pass `--status '*'` so closed issues that changed are included. All of these combine with the other filters and `--limit`/`--offset`.

### Run a saved query

Saved (custom) queries live in Redmine's UI. List them, then run one via `--query-id`:

```bash
rdm query list
rdm query list --type time

rdm issue list --query-id 40
rdm time list --query-id 112 --project 113
```

Important: a project-scoped query (scope shown as `project <id>` in `query list`) only resolves when you also pass `--project <id>`; without it the API returns 404. Global queries (scope `global`) run without `--project`. Query type is fixed at save time: use `--query-id` on `issue list` for issue queries and on `time list` for time-entry queries.

### Work with target versions (milestones)

```bash
rdm version list --project backend
rdm issue list --project backend --version "Milestone 1,Milestone 2" --status '*'
rdm issue update --id 123 --version "Milestone 2"
```

Issues expose their target version as `fixed_version` (`{id, name}`) in JSON. `--version` accepts IDs or names, repeatable or comma-separated. Names on `issue list` resolve within `--project` (required for names); on `issue update` they resolve within the issue's own project. IDs work anywhere.

### Work with relations and parent issues

```bash
rdm issue relation list --id 123
rdm issue relation add --id 123 --to 124 --type blocks
rdm issue relation add --id 123 --to 125 --type precedes --delay 2
rdm issue relation remove --relation-id 9
rdm issue update --id 125 --parent 123
rdm issue update --id 125 --parent none
rdm issue update --id 125 --assigned-to none   # unassign
rdm issue list --project backend --include-relations --format json
```

`issue get` JSON includes `parent` (`{id}`, omitted when none) and `relations` (`[{id, issue_id, issue_to_id, relation_type, delay}]`). A relation is stored once: when `issue_to_id` is the issue you asked about, read it inversely (`blocks` from #120 to #123 means #123 is blocked by #120). Remove relations by relation `id`, not issue ID. Types: `relates`, `duplicates`, `duplicated`, `blocks`, `blocked`, `precedes`, `follows`, `copied_to`, `copied_from`.

### Create or update an issue

```bash
rdm issue create \
  --project 1 \
  --subject "Implement user authentication" \
  --description "Add OAuth2 support" \
  --tracker 1 \
  --priority 2 \
  --assigned-to 5
```

`issue create` also takes `--status`, `--start-date`, `--due-date`, `--estimated-hours`, `--parent`, and `--cf`.

```bash
rdm issue update --id 123 --status 3 --done-ratio 50 --notes "Halfway done"

# Change tracker (must be enabled for the issue's project)
rdm issue update --id 123 --tracker 2

# Clear fields
rdm issue update --id 123 --due-date none --start-date none --assigned-to none
```

### Close or resolve an issue

There is no `close` command; set a status whose `is_closed` is `true`:

1. `rdm status list -f json`, then pick the closed status that matches the intent. Status names and which ones count as closed differ per instance; if several fit and the user didn't say, ask.
2. `rdm issue update --id 123 --status <id> --notes "Why it's closed"` (preview with `--dry-run` if unsure).
3. Read back with `rdm issue get --id 123` and confirm `status` and `closed_on`. Redmine workflows can reject a transition (422) for your role; report that rather than trying other statuses.

### Attachments

```bash
rdm issue attachment list --issue-id 123
rdm issue attachment upload --issue-id 123 --file ./logs/error.log --description "Error log"
rdm issue attachment upload --issue-id 123 --file ./out.txt --filename crash-2026-12-10.txt
rdm issue attachment download --id 789 --output ./downloads/
```

Upload attaches a local file to an existing issue; `--filename` overrides the stored name. Download writes to the current directory under the attachment's filename unless `--output` is given. Attachment commands don't support `--dry-run`, so confirm the target issue before uploading.

### Log or update time

```bash
rdm time create --issue 123 --hours 2.5 --activity Development --comment "Implemented feature X"
rdm time create --project 1 --hours 1.0 --activity Meeting --comment "Planning"
rdm time create --issue 123 --hours 3 --activity Development --spent-on 2026-12-08 --comment "Backfill"
```

`--spent-on` defaults to today; pass it whenever the user means another day ("yesterday", "Monday", a timesheet). `--user <id>` logs for someone else and needs admin rights.

Activity names (Development, Meeting, ...) are configured per instance and can differ per project. If unsure:

```bash
rdm time activities list
```

```bash
rdm time update --id 456 --hours 3.0 --comment "Adjusted after review"
rdm time delete --id 456
```

### Summaries and grouping

```bash
rdm time list --user me --from 2024-01-01 --to 2024-01-31 --group-by project
rdm time list --user me --from 2024-01-01 --to 2024-01-31 --group-by project -f json
```

`--group-by` fetches every matching entry and ignores `--limit`/`--offset`; JSON has `total_hours`, `total_count`, and per-group `subtotal`. Over 10,000 matching entries it fails with a validation error, so narrow with `--from`/`--to`, `--project`, or `--user`.

Before rdm 0.2.20 (`rdm --version`), `--group-by` grouped only the fetched page (at most 100 entries) without saying so. On those versions, page through ungrouped JSON and sum `hours` per group yourself.

Supported `--group-by` values:

- `user`
- `project`
- `activity`
- `issue`
- `spent_on`
- `cf_<id>`

### Activity over a period

```bash
rdm issue list --assigned-to me --status '*' --updated-since 2026-12-03 --sort updated_on:desc -f json
rdm issue list --assigned-to me --status closed --closed-since 2026-12-03 -f json
rdm time list --user me --from 2026-12-03 --to 2026-12-10 --limit 100 -f json
```

Building blocks for any "what happened since X" summary: issues changed, issues closed, and hours logged. Page each list fully before counting or totaling. Shape the summary the way the user asks; teams report differently.

## Text Formatting

`rdm` sends `--description`, `--notes` and `--comment` as raw strings. Redmine renders issue descriptions and notes with the instance's global text formatting setting: Textile, Markdown, or CommonMark Markdown (GitHub Flavored). Time-entry `--comment` is a short single-line plain-text field; never put markup there. Do not assume Markdown.

The Redmine REST API does not expose the setting. Users can record it on their profile (`rdm profile add ... --text-formatting <textile|markdown|common_mark>` or `rdm profile set --name <name> --text-formatting <value>`); `rdm config` then shows it, `null` in JSON when unset. Before writing multi-line or formatted text:

1. Use the format the user names, if they do.
2. Otherwise run `rdm config --format json` and use `data.text_formatting` if it is set (`markdown` and `common_mark` both take Markdown syntax).
3. Otherwise inspect existing text on the same instance: `rdm issue get --id <id> --format json` on a few recent issues and look at `description` and journal `notes`. `h2.`, `<pre>`, `@code@`, `"text":url` mean Textile; `##`, fenced code blocks, `[text](url)` mean Markdown. Suggest the user store what you found with `rdm profile set`; don't set it yourself.
4. If still unknown, write plain text: short paragraphs separated by blank lines, no headings, lists, or code blocks.

| Element     | Textile                        | Markdown / CommonMark           |
|-------------|--------------------------------|---------------------------------|
| Heading     | `h2. Title`                    | `## Title`                      |
| List        | `* item` (`# item` numbered)   | `- item` (`1. item` numbered)   |
| Code block  | `<pre>code</pre>`              | fenced block (```` ``` ````)    |
| Inline code | `@code@`                       | `` `code` ``                    |
| Link        | `"text":https://example.com`   | `[text](https://example.com)`   |
| Bold        | `*bold*`                       | `**bold**`                      |

Both render `#123` as an issue link. Pass real newlines (a here-doc, or `$'line1\n\nline2'` in bash), not a literal `\n`.

## Custom Fields

Use repeatable `--cf <id>=<value>` arguments for:

- issue filtering
- time-entry filtering
- issue create
- issue update
- time grouping by `cf_<id>`
- project filtering (`project list --cf`)

`project get` returns project custom fields (`custom_fields: [{id, name, value}]`), so read project-level metadata from there instead of calling the REST API directly.

To see which issue custom fields and trackers a project accepts before `issue create --cf`, use `rdm project get --id <id> --include trackers,issue_custom_fields -f json`. The entries are `{id, name}` only: required-ness and allowed values aren't exposed to non-admins. A 422 on create/update lists every rejected field (e.g. "Department cannot be blank"), so fill those in and retry.

Examples:

```bash
rdm issue create \
  --project 1 \
  --subject "High priority task" \
  --cf 5=urgent \
  --cf 6=backend
```

```bash
rdm issue update --id 123 --cf 5=normal --cf 7="Q2 2024"
```

```bash
rdm time list --from 2024-01-01 --to 2024-01-31 --cf 9=client-a
rdm time list --from 2024-01-01 --to 2024-01-31 --group-by cf_9
```

Rules:

- treat custom-field IDs as instance-specific
- do not invent IDs or allowed values
- if IDs are unknown, first inspect existing output or user-provided examples

## Agent Patterns

Prefer:

- `rdm ping` when auth or target instance is uncertain
- `rdm project list` or `rdm user list` to resolve IDs before writes
- `rdm issue list --format json` before `rdm issue get` when selecting one item from many
- `rdm time activities list` before `rdm time create` if activity naming is uncertain
- `rdm me` or `rdm user me` before using `me` in filters or assignments
- `rdm status list` before setting or interpreting a status ID
- for bulk writes (several issues or time entries): `--dry-run` each, show the user the plan, then apply and read back

Use `--dry-run` to preview write requests (create, update, delete, relation add/remove). It sends nothing and exits `0`: the default output prints `DRY RUN: <METHOD> <path> (no request sent)` and the body; JSON returns a success envelope whose `data` has the fields `dry_run` (always `true`), `method`, `path` and `body` (omitted for DELETE), e.g. `{"ok": true, "data": {"dry_run": true, "method": "PUT", "path": "/issues/123.json", "body": {"issue": {"notes": "x"}}}}`. Read-only `get` commands and attachment commands refuse `--dry-run` with a validation error (exit `2`). `--dry-run` is not available in MCP mode.

## Error Handling

Stable exit codes:

- `0` success
- `2` validation or argument error
- `3` authentication or configuration error
- `4` resource not found
- `5` API, server, or network error

## Gotchas

- treating the first page (25 by default) as the full result; check `meta.next_offset`
- trusting `--group-by` totals on rdm older than 0.2.20 (one page only)
- forgetting `--spent-on` when logging time for a day other than today
- expecting closed issues from `issue list` without `--status closed` or `--status '*'`
- updating an issue before resolving the correct issue ID
- guessing project IDs, user IDs, status IDs, tracker IDs, priority IDs, activity IDs, or custom-field IDs
- using the default (human-readable) output when exact downstream parsing is required
- writing Markdown into `--description` or `--notes` without checking the instance's text formatting (Textile instances render it as garbage)
- assuming `--search` combines with all issue-list filters
- treating a `--dry-run` success as a performed write (check `data.dry_run` in JSON)
- running a project-scoped saved query without `--project` (returns 404)
