//! Prompt-template commands — the OpenCode commands shape on the
//! weaver's substrate (C0 gap row 5, the C2 dogfood wave's rung B).
//!
//! OpenCode loads `commands/*.md`: each file is a named prompt
//! template (optional YAML frontmatter: `description`, `agent`,
//! `model`; body: the prompt), invoked as `/name arg…` with `$ARGUMENTS`
//! substituted. konro's nearest mechanism was the weaver — it already
//! assembles persona + context into a structured prompt — but nothing
//! produced the template surface. This module is that surface:
//!
//! - [`load_commands`] discovers and parses a `commands/` tree,
//!   fail closed on malformed frontmatter (the cognitive crate's
//!   discipline — same as [`crate::skill_md`], the loader names the
//!   file; an absent root is the S2 vanilla state).
//! - [`CommandSpec::expand`] substitutes `$ARGUMENTS` (OpenCode's
//!   exact token) into the body — the result is a `user_prompt` the
//!   weaver's [`assemble`](crate::assemble) consumes as-is.
//! - The frontmatter's `agent`/`model` carry the routing intent
//!   (which persona, which model) — the persona feeds `assemble`'s
//!   `persona_name`; the model is the rung-C seam's input.
//!
//! No named-command dispatch surface ships here: what a harness does
//! with the catalog (a `/command` parser, a model-facing list) is the
//! consumer's shape. The loader is the konro half; the wave's friction
//! log records the interactive-dispatch gap as C3 client surface.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::CognitiveError;

/// The `$ARGUMENTS` substitution token (OpenCode's own).
pub const ARGUMENTS_TOKEN: &str = "$ARGUMENTS";

/// A parsed command: a named prompt template plus its routing intent.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandSpec {
    /// Command name — the file's stem (e.g. `review` for
    /// `commands/review.md`).
    pub name: String,
    /// What the command does (the catalog text; `/`-listings show it).
    pub description: Option<String>,
    /// The persona (cognitive-core name) the command routes to.
    pub agent: Option<String>,
    /// The model the command routes to (rung C's seam: a
    /// `provider/model` string; `None` = the caller's default).
    pub model: Option<String>,
    /// The prompt template body (`$ARGUMENTS` is substituted on
    /// expansion).
    pub template: String,
}

impl CommandSpec {
    /// Expand the template with the invocation's arguments: every
    /// `$ARGUMENTS` occurrence is replaced (OpenCode substitutes all
    /// of them; a template with no token simply ignores the args).
    pub fn expand(&self, arguments: &str) -> String {
        if self.template.contains(ARGUMENTS_TOKEN) {
            self.template.replace(ARGUMENTS_TOKEN, arguments)
        } else {
            self.template.clone()
        }
    }
}

/// The loaded command catalog, addressable by name and iterated in
/// name order (a stable `/`-listing).
#[derive(Debug, Clone, Default)]
pub struct Commands {
    specs: BTreeMap<String, CommandSpec>,
}

impl Commands {
    /// An empty catalog (the vanilla default).
    pub fn new() -> Self {
        Self::default()
    }

    /// Build from parsed specs (a duplicate name is an error — two
    /// commands answering one name is a routing ambiguity, not a
    /// last-wins convenience).
    pub fn from_specs(specs: Vec<CommandSpec>) -> Result<Self, CognitiveError> {
        let mut map = BTreeMap::new();
        for spec in specs {
            if map.insert(spec.name.clone(), spec).is_some() {
                return Err(CognitiveError::Command {
                    name: map.keys().last().cloned().unwrap_or_default(),
                    detail: "duplicate command name".to_string(),
                });
            }
        }
        Ok(Self { specs: map })
    }

    /// Look up a command by name.
    pub fn get(&self, name: &str) -> Option<&CommandSpec> {
        self.specs.get(name)
    }

    /// All specs, in name order.
    pub fn list(&self) -> Vec<&CommandSpec> {
        self.specs.values().collect()
    }

    /// Number of commands.
    pub fn len(&self) -> usize {
        self.specs.len()
    }

    /// Whether the catalog is empty.
    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }
}

/// Discover and parse a `commands/` tree of `*.md` templates, fail
/// closed (malformed frontmatter names its file and stops the load —
/// a partial catalog that never names what it dropped is the vacuous
/// pass this crate's discipline exists to prevent; an absent root is
/// the S2 vanilla state, an empty catalog).
pub fn load_commands(root: &Path) -> Result<Commands, CognitiveError> {
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Commands::new()),
        Err(e) => return Err(e.into()),
    };
    let mut specs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let name = stem.to_string();
        let text = std::fs::read_to_string(&path).map_err(|e| CognitiveError::Command {
            name: name.clone(),
            detail: format!("unreadable: {e}"),
        })?;

        #[derive(serde::Deserialize, Default)]
        #[serde(default)]
        struct Frontmatter {
            description: Option<String>,
            agent: Option<String>,
            model: Option<String>,
        }

        // Frontmatter is optional (OpenCode's own default: a bare
        // body is a command with no description and no routing).
        let (fm, template) = match text
            .strip_prefix("---\n")
            .or_else(|| text.strip_prefix("---\r\n"))
        {
            Some(rest) => match rest.split_once("\n---") {
                Some((frontmatter, body)) => {
                    let fm: Frontmatter =
                        serde_yaml::from_str(frontmatter).map_err(|e| CognitiveError::Command {
                            name: name.clone(),
                            detail: format!("frontmatter is not valid YAML: {e}"),
                        })?;
                    (fm, body.trim_start_matches('\n').trim_end().to_string())
                }
                None => {
                    return Err(CognitiveError::Command {
                        name: name.clone(),
                        detail: "unterminated frontmatter (no closing `---`)".to_string(),
                    });
                }
            },
            None => (Frontmatter::default(), text.trim_end().to_string()),
        };

        if template.is_empty() {
            return Err(CognitiveError::Command {
                name: name.clone(),
                detail: "empty body — a command must carry a prompt".to_string(),
            });
        }
        specs.push(CommandSpec {
            name,
            description: fm.description,
            agent: fm.agent,
            model: fm.model,
            template,
        });
    }
    Commands::from_specs(specs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_cmd(root: &Path, file: &str, content: &str) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join(file), content).unwrap();
    }

    #[test]
    fn loads_frontmatter_and_body() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(
            tmp.path(),
            "review.md",
            "---\ndescription: Review the diff\nagent: auditor\nmodel: enmaas/glm-5.3\n---\nReview $ARGUMENTS against the gates.",
        );
        let commands = load_commands(tmp.path()).unwrap();
        assert_eq!(commands.len(), 1);
        let spec = commands.get("review").unwrap();
        assert_eq!(spec.description.as_deref(), Some("Review the diff"));
        assert_eq!(spec.agent.as_deref(), Some("auditor"));
        assert_eq!(spec.model.as_deref(), Some("enmaas/glm-5.3"));
        assert_eq!(
            spec.expand("the rung-A diff"),
            "Review the rung-A diff against the gates."
        );
    }

    #[test]
    fn bare_body_is_a_valid_command() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(tmp.path(), "status.md", "Summarize the board state.");
        let commands = load_commands(tmp.path()).unwrap();
        let spec = commands.get("status").unwrap();
        assert!(spec.description.is_none());
        assert!(spec.agent.is_none());
        assert!(spec.model.is_none());
        assert_eq!(spec.expand("ignored"), "Summarize the board state.");
    }

    #[test]
    fn arguments_token_substitutes_every_occurrence() {
        let spec = CommandSpec {
            name: "t".into(),
            description: None,
            agent: None,
            model: None,
            template: "First $ARGUMENTS then $ARGUMENTS".into(),
        };
        assert_eq!(spec.expand("X"), "First X then X");
    }

    #[test]
    fn a_template_without_the_token_ignores_arguments() {
        let spec = CommandSpec {
            name: "t".into(),
            description: None,
            agent: None,
            model: None,
            template: "No token here.".into(),
        };
        assert_eq!(spec.expand("dropped"), "No token here.");
    }

    #[test]
    fn non_markdown_files_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(tmp.path(), "real.md", "A prompt.");
        write_cmd(tmp.path(), "notes.txt", "not a command");
        std::fs::create_dir_all(tmp.path().join("subdir")).unwrap();
        let commands = load_commands(tmp.path()).unwrap();
        assert_eq!(commands.len(), 1);
        assert!(commands.get("real").is_some());
    }

    #[test]
    fn malformed_frontmatter_fails_closed_naming_the_command() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(
            tmp.path(),
            "broken.md",
            "---\ndescription: [unclosed\n---\nbody",
        );
        let err = load_commands(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("broken"), "{err}");
    }

    #[test]
    fn unterminated_frontmatter_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(
            tmp.path(),
            "open.md",
            "---\ndescription: never closed\nbody",
        );
        let err = load_commands(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("unterminated"), "{err}");
    }

    #[test]
    fn empty_body_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(tmp.path(), "hollow.md", "---\ndescription: x\n---\n  \n");
        let err = load_commands(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("empty body"), "{err}");
    }

    #[test]
    fn duplicate_names_are_an_error_not_last_wins() {
        let specs = vec![
            CommandSpec {
                name: "dup".into(),
                description: None,
                agent: None,
                model: None,
                template: "one".into(),
            },
            CommandSpec {
                name: "dup".into(),
                description: None,
                agent: None,
                model: None,
                template: "two".into(),
            },
        ];
        let err = Commands::from_specs(specs).unwrap_err();
        assert!(err.to_string().contains("duplicate"), "{err}");
    }

    #[test]
    fn absent_root_is_the_vanilla_state() {
        let tmp = tempfile::tempdir().unwrap();
        let commands = load_commands(&tmp.path().join("no-such-dir")).unwrap();
        assert!(commands.is_empty());
    }

    #[test]
    fn the_catalog_lists_in_name_order() {
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(tmp.path(), "b.md", "B");
        write_cmd(tmp.path(), "a.md", "A");
        let commands = load_commands(tmp.path()).unwrap();
        let names: Vec<&str> = commands.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["a", "b"]);
    }

    #[test]
    fn expansion_feeds_the_weaver_shape() {
        // The expanded command is a user_prompt the weaver consumes
        // as-is: the integration contract, pinned (assemble itself is
        // persona-dependent — an empty forge is the fail-closed
        // vanilla case, so this pins the EXPANSION, not the weave).
        let tmp = tempfile::tempdir().unwrap();
        write_cmd(
            tmp.path(),
            "audit.md",
            "---\nagent: auditor\n---\nAudit $ARGUMENTS with graded claims.",
        );
        let commands = load_commands(tmp.path()).unwrap();
        let spec = commands.get("audit").unwrap();
        let user_prompt = spec.expand("the rung-B diff");
        assert!(user_prompt.starts_with("Audit the rung-B diff"));
        assert_eq!(spec.agent.as_deref(), Some("auditor"));
    }
}
