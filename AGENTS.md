<!-- mcp-probe:context start -->
<!-- mcp-probe:context-version: 4.0.1 -->
## MCP (Call First)
Requires mcp-probe-kit configured. Read the skill before writing code: @.agents/skills/mcp-probe-kit/SKILL.md (or [When to call MCP](.agents/skills/mcp-probe-kit/SKILL.md)) (the skill file is created automatically on first MCP call).

- User only says "continue / start / keep going" -> **call `resume_plan` first**; pass `plan_id` if known, or only `project_root` to auto-resume the latest active/blocked plan; do not explore with Bash, call `workflow`, or restart `start_*` before confirming no resumable plan exists; after resuming with `mustContinue=true`, do not stop at reporting "resumed" — immediately run `nextStep/nextTool` and call `plan_heartbeat` after each step until blocked, canceled, or converged.
- Unsure which MCP tool to use -> `workflow` (returns tool selection guidance; decide yourself and clarify only when needed).
- MCP tools unavailable in the current session -> read the skill's "Execution channels & automatic fallback" section and invoke the matching CLI via `.mcp-probe-kit/bin/probe.*`; do not ask the user to install anything.
- New feature -> `start_feature` (searches memory first).
- Bug -> `start_bugfix` (searches memory first).
- UI -> `start_ui` (searches memory first).
- Unfamiliar code / impact analysis -> `code_insight` (`context` / `impact` / `auto`).
- Missing context -> `init_project_context`.
- Commit -> `gencommit`.

Context: read [project-context](./docs/project-context.md) before writing code (links to each doc under `docs/project-context/`).
Graph: read [latest](./docs/graph-insights/latest.md) before large changes; if stale, run `code_insight` with `mode=auto` and `save_to_docs=true`.
Memory (requires `MEMORY_QDRANT_URL` etc. configured):
- Search: `start_*` **auto-injects** full past experience on hit; use `search_memory` mid-task; use `read_memory_asset` for a single item.
- Save: for cross-repo shared memories, **omit** `source_project`/`source_path`; put paths inside `content` and search keywords in `summary`.
- Update: update existing assets in place with `update_memory_asset` by `asset_id` (preserves ID).
- Clean up: remove stale/wrong/duplicate entries with `delete_memory_asset` (check with `read_memory_asset` first).
- After each bug verification round, prepare success/failure/falsification/regression candidates in `plan_heartbeat`; call `memorize_asset` after `converge` passes.
- After feature/UI verification, prepare candidates in `plan_heartbeat`; call `memorize_asset` with `type=pattern`/`component` after `converge` passes.
<!-- mcp-probe:context end -->
