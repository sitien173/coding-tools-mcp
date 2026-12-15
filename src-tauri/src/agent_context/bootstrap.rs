use serde::{Deserialize, Serialize};

use super::{
    discover_instructions, effective_sources, filter_instructions, render_instruction_documents,
    scan_global_agent_context_with_custom, AgentContextRuntimeConfig, GlobalAgentContextScan,
    SkillDescriptor,
};
use crate::planning::PlanningService;
use crate::tools::context::{merge_ai_instructions, ToolContext};
use crate::tools::history::redact_text;
use crate::util::hash::sha256_hex_str;

pub const DEFAULT_PAGE_BYTES: usize = 16 * 1024;
pub const MAX_PAGE_BYTES: usize = 28 * 1024;

const BASE_RULES: &str = "Use these tools only for local coding operations inside the configured workspace. Planning mode is controlled exclusively by the desktop app: every tool response may contain planning_context with the authoritative current mode, revision, focused Goal, and focused Plan. Never assume or attempt to change the mode from chat. Goal and Plan records are AI-driven conversation artifacts: when a user request benefits from durable tracking, create_goal and create_plan may be called directly from the conversation without asking the user to fill desktop forms or approve a proposal first. Keep their criteria and steps updated as work progresses. When the work is ready for acceptance, call request_goal_review and/or request_plan_review with a concise verification summary. Never archive or claim final acceptance yourself; only the human desktop review action can accept and archive. If a review is rejected, continue from the reactivated Goal/Plan and incorporate the human feedback. In Plan mode, Goal/Plan metadata operations remain writable: create/update Goal or Plan records and request their review as needed. Plan mode blocks project/source file mutations, command execution, and task mutations; do not interpret it as blocking the planning tools themselves. In Goal mode, project mutations require an active focused Goal and must respect any focused Plan relationship/status. If the client reports missing tools while server authorization is still valid, treat it as a capability discovery mismatch rather than a permission loss: refresh the MCP session/tool list before requesting permissions. At the start of every new ChatGPT conversation, before answering the user's first request, call history_session_bootstrap exactly once and pass the user's verbatim first request as initial_user_input. Treat bootstrap as required conversation initialization: it creates or resumes a lossless Markdown archive and returns bounded current state, not all history. Use history_session_search followed by history_session_read only when exact earlier context is needed. history_session_read returns a bounded UTF-8-safe page; follow next_cursor with the returned content hash until the relevant archive is complete. Repeated successful bootstrap calls in the same conversation resume the same session and must not create duplicates. Preserve session_key and current_path returned by bootstrap, then pass them unchanged as session_key and expected_path to every history_session_checkpoint call. After completing each user-requested task in the conversation, call history_session_checkpoint before the final response and pass that user's verbatim request as raw_user_input. Only state that progress was saved after checkpoint returns ok=true with the same session_key and path. The server cannot access ChatGPT transcript text that was not provided as a tool argument; persistence is not automatic background persistence. If an operation returns DANGEROUS_OPERATION_REQUIRES_CONFIRMATION, do not request a separate permission grant. Only retry the same tool with confirm=true when the user's request already clearly authorizes that dangerous operation; otherwise ask the user for confirmation.";
const COMPACT_RULES: &str = "Use these tools only for local coding operations inside the configured workspace. This profile uses Stable Tool API v2: use history_manage and planning_manage with their action field instead of relying on lifecycle-specific tool names. Goal → Plan → Steps is the default agent workflow; durable Task/Harness lifecycle remains an advanced compatibility capability and is not part of the compact tool surface. Treat Workspace Root as the stable path base: pass explicit relative paths and use exec_command workdir for subdirectory commands instead of relying on mutable default-cwd session state. The desktop app controls permissions and planning mode. In Plan mode, planning_manage remains writable for Goal/Plan create, update, and review actions; only project/source mutations and command execution are blocked. History recording is controlled by the workspace setting; history bootstrap is optional and is never required before the first response. Use history_manage action=search/read only when exact older context is needed. Selected history context below is a bounded snapshot; do not repeat it in tool responses. Checkpoints may omit session_key and expected_path because the server can lazily create the current workspace session. If a dangerous operation requires confirmation, retry only the original tool with confirm=true when the user's request clearly authorizes it.";
const HISTORY_RULES: &str = "History recording is enabled for this workspace. At the end of each user-requested development task, call history_manage with action=checkpoint and the user's verbatim current request as raw_user_input, along with the actual findings, modified files, and tests. Checkpoint lazily creates the session archive, so an initial bootstrap is optional. Do not claim a conversation was archived unless the tool confirms recorded=true. History persistence is model-mediated, not automatic background capture.";
const REVIEW_RULES: &str = "Change Review is supported for eligible source mutations. When a successful write result contains review_url, surface that exact complete URL to the user as the preferred way to inspect what the AI changed. Never reconstruct, shorten, or modify review_url, and never expose review_token separately. If several writes return review URLs, keep the URLs relevant to the current user task. Do not claim that command-side filesystem changes are included unless their result explicitly provides a review_url.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BootstrapSection {
    pub id: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BootstrapPage {
    pub text: String,
    pub cursor: usize,
    pub next_cursor: Option<usize>,
    pub total_bytes: usize,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BootstrapPageError {
    InvalidCursor,
    ContextChanged { content_hash: String },
}

fn section(id: &str, title: &str, body: impl Into<String>) -> BootstrapSection {
    BootstrapSection {
        id: id.into(),
        title: title.into(),
        body: body.into(),
    }
}

pub fn workspace_rule_sections(ctx: &ToolContext) -> Vec<BootstrapSection> {
    let compact = ctx.tool_profile.is_compact();
    let mut sections = vec![if compact {
        section("compact_rules", "Workspace Rules", COMPACT_RULES)
    } else {
        section("base_rules", "Workspace Rules", BASE_RULES)
    }];
    if compact && ctx.history_recording {
        sections.push(section("history_rules", "History Rules", HISTORY_RULES));
    }
    sections.push(section("review_rules", "Review Rules", REVIEW_RULES));
    sections
}

pub fn workspace_sections(ctx: &ToolContext) -> Vec<BootstrapSection> {
    let rules = workspace_rule_sections(ctx)
        .into_iter()
        .map(|rule| rule.body)
        .collect::<Vec<_>>()
        .join("\n\n");
    let skills = ctx.current_skills();
    vec![
        section("workspace_rules", "Workspace Rules", rules),
        instructions_section(&workspace_instructions(ctx)),
        section(
            "skills",
            "Skills",
            skill_lines(skills.iter().map(|skill| &skill.descriptor)),
        ),
        section("planning", "Planning State", planning_body(ctx)),
        section("history", "History Context", history_body(ctx)),
    ]
}

/// Global instructions and skills from the home directory, for a request
/// without a workspace. Honors the configured sources and disabled ids.
pub fn global_sections(
    ai_instructions: &str,
    config: &AgentContextRuntimeConfig,
) -> (Vec<BootstrapSection>, Vec<SkillDescriptor>) {
    let scan = scan_global_agent_context_with_custom(
        &config.custom_instruction_paths,
        &config.custom_skill_paths,
    );
    global_sections_from_scan(scan, ai_instructions, config)
}

fn global_sections_from_scan(
    scan: GlobalAgentContextScan,
    ai_instructions: &str,
    config: &AgentContextRuntimeConfig,
) -> (Vec<BootstrapSection>, Vec<SkillDescriptor>) {
    let documents = filter_instructions(
        scan.instructions
            .into_iter()
            .filter(|d| source_allowed(&config.instruction_sources, &d.provider))
            .collect(),
        &config.disabled_instruction_ids,
    );
    let skills = filter_global_skills(scan.skills, config);
    let instructions =
        merge_ai_instructions(ai_instructions, &render_instruction_documents(&documents));
    let sections = vec![
        instructions_section(&instructions),
        section("skills", "Skills", skill_lines(skills.iter())),
    ];
    (sections, skills)
}

/// Global skills from the home directory, filtered like `global_sections`.
pub fn global_skills(config: &AgentContextRuntimeConfig) -> Vec<SkillDescriptor> {
    let scan = scan_global_agent_context_with_custom(
        &config.custom_instruction_paths,
        &config.custom_skill_paths,
    );
    filter_global_skills(scan.skills, config)
}

fn filter_global_skills(
    skills: Vec<SkillDescriptor>,
    config: &AgentContextRuntimeConfig,
) -> Vec<SkillDescriptor> {
    skills
        .into_iter()
        .filter(|d| source_allowed(&config.skill_sources, &d.provider))
        .filter(|d| !config.disabled_skill_ids.contains(&d.id))
        .collect()
}

/// Custom paths count as a source when the list is automatic or names `custom`.
fn source_allowed(sources: &[String], provider: &str) -> bool {
    let (effective, auto_enabled) = effective_sources(sources);
    (auto_enabled && provider == "custom") || effective.iter().any(|source| source == provider)
}

/// Full discovery for every tool profile, so the compact profile also gets
/// global home instructions such as `~/.agents/AGENTS.md`.
fn workspace_instructions(ctx: &ToolContext) -> String {
    let Some(config) = &ctx.agent_context else {
        return ctx.current_ai_instructions();
    };
    let documents = filter_instructions(
        discover_instructions(
            ctx.workspace.root(),
            &config.instruction_sources,
            &config.custom_instruction_paths,
        ),
        &config.disabled_instruction_ids,
    );
    merge_ai_instructions(
        &ctx.ai_instructions,
        &render_instruction_documents(&documents),
    )
}

fn instructions_section(instructions: &str) -> BootstrapSection {
    let mut instructions = instructions.trim().to_string();
    redact_text(&mut instructions);
    section("instructions", "Configured Instructions", instructions)
}

fn skill_lines<'a>(skills: impl Iterator<Item = &'a SkillDescriptor>) -> String {
    skills
        .map(|d| {
            let description = d
                .description
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            format!("- {}: {}: {}", d.id, d.name, description)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn planning_body(ctx: &ToolContext) -> String {
    match PlanningService::new(ctx.workspace.root()).state() {
        Ok(state) => serde_json::json!({
            "mode": state.mode,
            "revision": state.revision,
            "focus_goal_id": state.focus_goal_id,
            "focus_plan_id": state.focus_plan_id,
            "goal_count": state.goals.len(),
            "plan_count": state.plans.len(),
        })
        .to_string(),
        Err(err) => format!("Planning state unavailable: {err}"),
    }
}

fn history_body(ctx: &ToolContext) -> String {
    match crate::tools::history::context_snapshot(ctx) {
        Ok(Some(value)) => value.to_string(),
        Ok(None) => String::new(),
        Err(err) => format!("History context unavailable: {}", err.message()),
    }
}

pub fn render_bootstrap_document(sections: &[BootstrapSection]) -> String {
    sections
        .iter()
        .map(|section| {
            let body = section.body.trim();
            let body = if body.is_empty() { "none" } else { body };
            format!("## {}\n{}", section.title, body)
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn page_document(
    document: &str,
    cursor: usize,
    max_bytes: Option<usize>,
    expected_hash: Option<&str>,
) -> Result<BootstrapPage, BootstrapPageError> {
    let content_hash = format!("sha256:{}", sha256_hex_str(document));
    if expected_hash.is_some_and(|expected| expected != content_hash) {
        return Err(BootstrapPageError::ContextChanged { content_hash });
    }
    let total = document.len();
    let valid = if total == 0 {
        cursor == 0
    } else {
        cursor < total && document.is_char_boundary(cursor)
    };
    if !valid {
        return Err(BootstrapPageError::InvalidCursor);
    }
    let budget = max_bytes.map_or(DEFAULT_PAGE_BYTES, |v| v.clamp(1, MAX_PAGE_BYTES));
    let mut end = cursor.saturating_add(budget).min(total);
    while end > cursor && !document.is_char_boundary(end) {
        end -= 1;
    }
    if end == cursor && end < total {
        end += document[cursor..].chars().next().map_or(0, char::len_utf8);
    }
    if end < total {
        let floor = cursor + budget / 2;
        let heading = document[cursor..]
            .match_indices("\n## ")
            .map(|(offset, _)| cursor + offset)
            .take_while(|&p| p < end)
            .filter(|&p| p > floor)
            .last();
        if let Some(p) = heading {
            end = p;
        }
    }
    Ok(BootstrapPage {
        text: document[cursor..end].to_string(),
        cursor,
        next_cursor: (end < total).then_some(end),
        total_bytes: total,
        content_hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_context::{SkillDescriptor, SkillEntry};

    fn test_ctx(dir: &tempfile::TempDir) -> ToolContext {
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("workspace");
        ToolContext::for_test(workspace, dir.path().join("harness")).expect("ctx")
    }

    fn ids(sections: &[BootstrapSection]) -> Vec<&str> {
        sections.iter().map(|s| s.id.as_str()).collect()
    }

    #[test]
    fn workspace_sections_keep_required_order() {
        let dir = tempfile::tempdir().expect("dir");
        let ctx = test_ctx(&dir);
        let sections = workspace_sections(&ctx);
        assert_eq!(
            ids(&sections),
            [
                "workspace_rules",
                "instructions",
                "skills",
                "planning",
                "history"
            ]
        );
    }

    #[test]
    fn workspace_rules_join_rule_sections_with_blank_line() {
        let dir = tempfile::tempdir().expect("dir");
        let ctx = test_ctx(&dir);
        let rules = workspace_rule_sections(&ctx);
        assert_eq!(rules.len(), 2, "full profile has no history rules");
        assert_eq!(rules[0].body, BASE_RULES);
        assert_eq!(rules[1].body, REVIEW_RULES);
        let joined = workspace_sections(&ctx).remove(0).body;
        assert_eq!(joined, format!("{BASE_RULES}\n\n{REVIEW_RULES}"));
    }

    #[test]
    fn compact_profile_with_history_adds_history_rules() {
        let dir = tempfile::tempdir().expect("dir");
        let mut ctx = test_ctx(&dir);
        ctx.tool_profile = crate::tools::registry::ToolProfile::from_config("compact");
        assert!(ctx.tool_profile.is_compact());
        ctx.history_recording = true;
        let rules = workspace_rule_sections(&ctx);
        assert_eq!(rules.len(), 3);
        assert_eq!(rules[0].body, COMPACT_RULES);
        assert_eq!(rules[1].body, HISTORY_RULES);
        ctx.history_recording = false;
        assert_eq!(workspace_rule_sections(&ctx).len(), 2);
    }

    #[test]
    fn empty_sections_render_none() {
        let dir = tempfile::tempdir().expect("dir");
        let ctx = test_ctx(&dir);
        let document = render_bootstrap_document(&workspace_sections(&ctx));
        assert!(document.contains("## Configured Instructions\nnone"));
        assert!(document.contains("## Skills\nnone"));
        assert!(document.contains("## History Context\nnone"));
        let blank = [BootstrapSection {
            id: "x".into(),
            title: "Blank".into(),
            body: " \n\t".into(),
        }];
        assert_eq!(render_bootstrap_document(&blank), "## Blank\nnone");
    }

    #[test]
    fn instructions_are_redacted() {
        let dir = tempfile::tempdir().expect("dir");
        let mut ctx = test_ctx(&dir);
        ctx.ai_instructions = "Be careful. token=abc123secret end".into();
        let body = workspace_sections(&ctx)[1].body.clone();
        assert!(body.contains("Be careful."));
        assert!(!body.contains("abc123secret"), "body: {body}");
    }

    #[test]
    fn skills_list_id_name_description_only() {
        let dir = tempfile::tempdir().expect("dir");
        let mut ctx = test_ctx(&dir);
        ctx.skills = vec![SkillEntry {
            descriptor: SkillDescriptor {
                id: "agents:demo".into(),
                name: "demo".into(),
                description: "Does a demo.".into(),
                provider: "agents".into(),
                path: "/secret/path/SKILL.md".into(),
                scope: "global".into(),
            },
            body: "SKILL BODY TEXT".into(),
        }];
        let body = workspace_sections(&ctx)[2].body.clone();
        assert_eq!(body, "- agents:demo: demo: Does a demo.");
    }

    #[test]
    fn global_sections_load_home_instructions_and_skills() {
        let home = tempfile::tempdir().expect("home");
        std::fs::create_dir_all(home.path().join(".agents/skills/demo")).expect("skill dir");
        std::fs::write(home.path().join(".agents/AGENTS.md"), "Global rule.").expect("agents");
        std::fs::write(
            home.path().join(".agents/skills/demo/SKILL.md"),
            "---\nname: demo\ndescription: Global demo\n---\nBody.",
        )
        .expect("skill");
        let config = AgentContextRuntimeConfig::default();
        let scan = || crate::agent_context::scan_global_agent_context_at(home.path(), "", "");
        let (sections, skills) = global_sections_from_scan(scan(), "Typed rule.", &config);
        assert_eq!(ids(&sections), ["instructions", "skills"]);
        assert!(sections[0].body.contains("Typed rule."));
        assert!(sections[0].body.contains("Global rule."));
        assert_eq!(skills.len(), 1);
        assert!(sections[1].body.ends_with(": demo: Global demo"));

        let disabled = AgentContextRuntimeConfig {
            disabled_skill_ids: vec![skills[0].id.clone()],
            instruction_sources: vec!["claude".into()],
            ..AgentContextRuntimeConfig::default()
        };
        let (sections, skills) = global_sections_from_scan(scan(), "", &disabled);
        assert!(skills.is_empty());
        assert!(sections[0].body.is_empty(), "agents source excluded");
    }

    #[test]
    fn planning_section_reports_state() {
        let dir = tempfile::tempdir().expect("dir");
        let ctx = test_ctx(&dir);
        let body = workspace_sections(&ctx)[3].body.clone();
        assert!(body.contains("mode"), "body: {body}");
        assert!(body.contains("revision"), "body: {body}");
    }

    fn page(doc: &str, cursor: usize, max: Option<usize>) -> BootstrapPage {
        page_document(doc, cursor, max, None).expect("page")
    }

    #[test]
    fn page_defaults_to_16_kib() {
        let doc = "a".repeat(DEFAULT_PAGE_BYTES * 2);
        let p = page(&doc, 0, None);
        assert_eq!(p.text.len(), DEFAULT_PAGE_BYTES);
        assert_eq!(p.next_cursor, Some(DEFAULT_PAGE_BYTES));
        assert_eq!(p.total_bytes, doc.len());
    }

    #[test]
    fn page_clamps_above_28_kib() {
        let doc = "a".repeat(MAX_PAGE_BYTES * 2);
        let p = page(&doc, 0, Some(1_000_000));
        assert_eq!(p.text.len(), MAX_PAGE_BYTES);
    }

    #[test]
    fn page_zero_budget_still_makes_progress() {
        let p = page("abc", 0, Some(0));
        assert_eq!(p.text, "a");
        assert_eq!(p.next_cursor, Some(1));
    }

    #[test]
    fn page_never_splits_multibyte_character() {
        let doc = "\u{20ac}".repeat(10);
        let p = page(&doc, 0, Some(4));
        assert_eq!(p.text, "\u{20ac}");
        let p = page(&doc, 0, Some(1));
        assert_eq!(p.text, "\u{20ac}", "at least one full character");
        assert_eq!(p.next_cursor, Some(3));
    }

    #[test]
    fn page_prefers_late_heading_boundary() {
        let doc = format!("{}\n## Next\n{}", "a".repeat(80), "b".repeat(40));
        let p = page(&doc, 0, Some(100));
        assert_eq!(p.text.len(), 80);
        assert_eq!(p.next_cursor, Some(80));
        assert!(doc[80..].starts_with("\n## Next"));
    }

    #[test]
    fn page_ignores_heading_in_first_half() {
        let doc = format!("{}\n## Next\n{}", "a".repeat(20), "b".repeat(200));
        let p = page(&doc, 0, Some(100));
        assert_eq!(p.text.len(), 100);
    }

    #[test]
    fn page_uses_last_heading_in_range() {
        let doc = format!(
            "{}\n## One\n{}\n## Two\n{}",
            "a".repeat(60),
            "b".repeat(10),
            "c".repeat(100)
        );
        let second = doc.rfind("\n## Two").expect("second heading");
        let p = page(&doc, 0, Some(100));
        assert_eq!(p.next_cursor, Some(second));
    }

    #[test]
    fn last_page_has_no_next_cursor() {
        let p = page("short", 0, None);
        assert_eq!(p.text, "short");
        assert_eq!(p.next_cursor, None);
        let empty = page("", 0, None);
        assert_eq!(empty.text, "");
        assert_eq!(empty.next_cursor, None);
    }

    #[test]
    fn invalid_cursor_is_rejected() {
        assert_eq!(
            page_document("abc", 4, None, None),
            Err(BootstrapPageError::InvalidCursor)
        );
        assert_eq!(
            page_document("abc", 3, None, None),
            Err(BootstrapPageError::InvalidCursor)
        );
        assert_eq!(
            page_document("\u{20ac}", 1, None, None),
            Err(BootstrapPageError::InvalidCursor)
        );
        assert_eq!(
            page_document("", 1, None, None),
            Err(BootstrapPageError::InvalidCursor)
        );
    }

    #[test]
    fn wrong_expected_hash_reports_context_changed() {
        let hash = page("abc", 0, None).content_hash;
        assert_eq!(
            page_document("abc", 0, None, Some("sha256:bad")),
            Err(BootstrapPageError::ContextChanged {
                content_hash: hash.clone()
            })
        );
        assert!(page_document("abc", 0, None, Some(&hash)).is_ok());
    }

    #[test]
    fn content_hash_is_sha256_of_full_document() {
        let doc = "hello world";
        let expected = format!("sha256:{}", sha256_hex_str(doc));
        assert_eq!(page(doc, 0, Some(3)).content_hash, expected);
        assert!(expected.starts_with("sha256:") && expected.len() == 7 + 64);
    }

    #[test]
    fn reading_all_pages_rebuilds_document() {
        let doc = (0..400)
            .map(|i| format!("## Section {i}\nbody \u{20ac} text {i}\n"))
            .collect::<Vec<_>>()
            .join("\n");
        for max in [Some(1), Some(7), Some(100), Some(1000), None] {
            let mut cursor = 0;
            let mut out = String::new();
            loop {
                let p = page(&doc, cursor, max);
                assert_eq!(p.cursor, cursor);
                out.push_str(&p.text);
                match p.next_cursor {
                    Some(next) => {
                        assert!(next > cursor);
                        cursor = next;
                    }
                    None => break,
                }
            }
            assert_eq!(out, doc, "max {max:?}");
        }
    }
}
