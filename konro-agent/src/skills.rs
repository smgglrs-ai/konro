//! The agent-side `skill` tool — the OpenCode model-invoked skill
//! load, on konro's tool loop (C0 gap row 4's tool half, the C2
//! dogfood wave's rung A).
//!
//! OpenCode's shape: the model SEES a skill catalog (name +
//! description per skill) and invokes `skill(name)`; the SKILL.md
//! content arrives as the tool result — instructions the model then
//! follows. No injection machinery: the tool result IS the
//! instruction text, in the conversation, from the model's own
//! request.
//!
//! This is an AGENT-LOCAL tool, not a gateway tool: the skill cards
//! live in the harness (loaded from a SKILL.md tree by
//! [`konro_cognitive::skill_md`]), so the load needs no server
//! round-trip — and a gateway tool would land in held noren, outside
//! this wave's surface. The loop injects the tool definition when a
//! [`SkillStore`] is configured and intercepts its calls before the
//! MCP dispatch.

use std::collections::HashMap;
use std::path::Path;

use konro_cognitive::SkillCard;
use noren_protocol::CallToolResult;
use noren_protocol::compat::CallToolResultExt;

/// The local tool's name (kept stable with OpenCode's own tool).
pub const SKILL_TOOL: &str = "skill";

/// Loaded skills addressable by name — the harness-side catalog.
#[derive(Debug, Clone, Default)]
pub struct SkillStore {
    cards: HashMap<String, SkillCard>,
}

impl SkillStore {
    /// Load a SKILL.md tree, fail closed (the cognitive loader's own
    /// discipline: the first malformed skill names its file).
    pub fn load(root: impl AsRef<Path>) -> Result<Self, konro_cognitive::CognitiveError> {
        let cards = konro_cognitive::skill_md::load_skill_md_checked(root.as_ref())?;
        Ok(Self::from_cards(cards))
    }

    /// Build from already-loaded cards (duplicate names keep the
    /// first — pipeline dedup semantics).
    pub fn from_cards(cards: Vec<SkillCard>) -> Self {
        let mut map = HashMap::new();
        for card in cards {
            map.entry(card.name.clone()).or_insert(card);
        }
        Self { cards: map }
    }

    /// The model-facing catalog: `name: description` lines (the
    /// description falls back to the first keywords when a card
    /// carries none — YAML-authored cards).
    pub fn catalog(&self) -> String {
        let mut names: Vec<&String> = self.cards.keys().collect();
        names.sort();
        names
            .into_iter()
            .map(|name| {
                let card = &self.cards[name];
                let what = card
                    .description
                    .as_deref()
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        if card.keywords.is_empty() {
                            String::new()
                        } else {
                            format!("(keywords: {})", card.keywords.join(", "))
                        }
                    });
                format!("- {name}: {what}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Look up a skill by name.
    pub fn get(&self, name: &str) -> Option<&SkillCard> {
        self.cards.get(name)
    }

    /// Number of loaded skills.
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Whether no skills are loaded.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

/// The `skill` tool's description: what the tool does plus the
/// catalog (OpenCode puts the catalog in the tool description — the
/// model reads it to decide whether to invoke).
pub fn skill_tool_description(store: &SkillStore) -> String {
    format!(
        "Load a skill's instructions into the conversation. \
         Available skills:\n{}",
        store.catalog()
    )
}

/// The tool's input schema: `{ "name": "<skill>" }`.
pub fn skill_tool_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "name": {
                "type": "string",
                "description": "The skill to load (see the tool description's catalog)"
            }
        },
        "required": ["name"]
    })
}

/// Handle a `skill` invocation locally: the named card's content is
/// the tool result — the instructions, in the conversation, from the
/// model's own request. Unknown names fail closed with the catalog
/// (the model can correct itself without another round-trip to
/// anything).
pub fn handle_skill_call(arguments: &serde_json::Value, store: &SkillStore) -> CallToolResult {
    let Some(name) = arguments.get("name").and_then(|v| v.as_str()) else {
        return CallToolResult::error_msg(
            "skill: missing required argument 'name' (the skill to load)",
        );
    };
    match store.get(name) {
        Some(card) => CallToolResult::text(card.content.clone()),
        None => CallToolResult::error_msg(format!(
            "skill: unknown skill '{name}' — available skills:\n{}",
            store.catalog()
        )),
    }
}

/// Whether a tool name is the local skill tool (the loop's dispatch
/// seam checks this before the MCP round-trip).
pub fn is_skill_tool(name: &str) -> bool {
    name == SKILL_TOOL
}

/// The skill tool as the loop's tool surface sees it (the OpenCode
/// convention: the catalog rides the tool description — the model
/// reads it to decide whether to invoke).
pub fn skill_response_tool(store: &SkillStore) -> noren_model::ResponseTool {
    noren_model::ResponseTool {
        kind: "function".to_string(),
        name: SKILL_TOOL.to_string(),
        description: Some(skill_tool_description(store)),
        parameters: Some(skill_tool_schema()),
        strict: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, description: Option<&str>, content: &str) -> SkillCard {
        SkillCard {
            name: name.to_string(),
            keywords: vec![],
            content: content.to_string(),
            description: description.map(String::from),
        }
    }

    #[test]
    fn catalog_lists_name_and_description() {
        let store = SkillStore::from_cards(vec![
            card(
                "git-discipline",
                Some("Never rewrite history"),
                "Run the gates first.",
            ),
            card("bare", None, "No description; keywords carry it."),
        ]);
        let catalog = store.catalog();
        assert!(
            catalog.contains("- git-discipline: Never rewrite history"),
            "{catalog}"
        );
        assert!(catalog.contains("- bare:"), "{catalog}");
    }

    #[test]
    fn the_tool_description_carries_the_catalog() {
        let store = SkillStore::from_cards(vec![card(
            "git-discipline",
            Some("Never rewrite history"),
            "Run the gates first.",
        )]);
        let desc = skill_tool_description(&store);
        assert!(desc.starts_with("Load a skill's instructions"));
        assert!(desc.contains("git-discipline"), "{desc}");
    }

    #[test]
    fn skill_call_returns_the_card_content() {
        let store =
            SkillStore::from_cards(vec![card("s", None, "Instruction body the model follows.")]);
        let result = handle_skill_call(&serde_json::json!({"name": "s"}), &store);
        let text = crate::extract_text(&result);
        assert_eq!(text, "Instruction body the model follows.");
    }

    #[test]
    fn unknown_skill_names_the_catalog() {
        let store = SkillStore::from_cards(vec![card("known", Some("a known skill"), "content")]);
        let result = handle_skill_call(&serde_json::json!({"name": "nope"}), &store);
        let text = crate::extract_text(&result);
        assert!(text.contains("unknown skill 'nope'"), "{text}");
        assert!(text.contains("known"), "{text}");
    }

    #[test]
    fn missing_name_argument_fails_closed() {
        let store = SkillStore::default();
        let result = handle_skill_call(&serde_json::json!({}), &store);
        let text = crate::extract_text(&result);
        assert!(text.contains("missing required argument"), "{text}");
    }

    #[test]
    fn load_reads_a_skill_md_tree() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("git-discipline");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("SKILL.md"),
            "---\nname: git-discipline\ndescription: Never rewrite history\n---\nRun the gates first.",
        )
        .unwrap();
        let store = SkillStore::load(tmp.path()).unwrap();
        assert_eq!(store.len(), 1);
        assert!(store.get("git-discipline").is_some());
    }
}
