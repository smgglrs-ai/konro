//! SKILL.md file discovery — the OpenCode skill shape on the
//! cognitive substrate (C0 gap row 4, the C2 dogfood wave's rung A).
//!
//! OpenCode discovers skills as directories each containing a
//! `SKILL.md` (YAML frontmatter: `name`, `description`; body: the
//! instructions). konro-cognitive already models skills as
//! [`SkillCard`]s loaded by the [`crate::skill_pipeline::SkillSource`]
//! trait — this module is the file-format adapter: SKILL.md trees
//! become cards a [`SkillPipeline`] can merge like any other source.
//!
//! Mapping (the card is the substrate; the format is the adapter):
//!
//! - `name`   ← frontmatter `name`, falling back to the skill's
//!   directory name (OpenCode's own fallback) — a frontmatter name
//!   that disagrees with the directory is an error, not a silent
//!   rename (fail closed; the discovery path reports it).
//! - `description` ← frontmatter `description` (new optional card
//!   field; the model-facing catalog text — OpenCode shows it to the
//!   model deciding whether to invoke the skill).
//! - `keywords` ← frontmatter `keywords` when present, else the
//!   description's own words lowercased (the weaver's keyword
//!   matcher then works without the author writing a keyword list).
//! - `content` ← the markdown body (the instructions the model
//!   receives on invocation).
//!
//! Malformed files are NOT silently skipped: [`load_skill_md_checked`]
//! fails closed naming the file (the cognitive crate's discipline —
//! `assemble` fails on unknown personas, the skill loader fails on
//! malformed skills); the [`SkillSource`] impl (whose signature is
//! lossy by construction) delegates and logs what it dropped, so a
//! pipeline consumer never mistakes a partial load for a complete one
//! without a trace line saying otherwise.

use std::path::{Path, PathBuf};

use crate::error::CognitiveError;
use crate::skill_pipeline::SkillSource;
use crate::types::SkillCard;

/// A SKILL.md tree loader (the OpenCode discovery shape).
#[derive(Debug, Clone)]
pub struct SkillMdSource {
    root: PathBuf,
}

impl SkillMdSource {
    /// Discover skills under `root`: every directory containing a
    /// `SKILL.md` is a skill.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The root this source scans.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl SkillSource for SkillMdSource {
    fn load(&self) -> Vec<SkillCard> {
        match load_skill_md_checked(&self.root) {
            Ok(cards) => cards,
            Err(e) => {
                // Fail-closed surfaces exist on load_skill_md_checked;
                // the lossy trait signature gets the loudest log the
                // pipeline can carry.
                tracing::error!(error = %e, "SKILL.md load failed — source yields ZERO cards (fail closed)");
                Vec::new()
            }
        }
    }

    fn name(&self) -> &str {
        "skill-md"
    }
}

/// A parsed SKILL.md: frontmatter fields plus the body.
#[derive(Debug, PartialEq)]
struct ParsedSkillMd {
    name: String,
    description: Option<String>,
    keywords: Vec<String>,
    content: String,
}

/// Parse one SKILL.md: `---`-delimited YAML frontmatter, then the
/// markdown body. An empty body is an error — a skill that carries no
/// instructions is a name with nothing to teach (fail closed).
fn parse_skill_md(path: &Path, text: &str) -> Result<ParsedSkillMd, CognitiveError> {
    let rest = match text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    {
        Some(rest) => rest,
        None => {
            return Err(CognitiveError::SkillMd {
                path: path.display().to_string(),
                detail: "missing frontmatter delimiter (must open with `---`)".to_string(),
            });
        }
    };
    let (frontmatter, body) = match rest.split_once("\n---") {
        Some(split) => split,
        None => {
            return Err(CognitiveError::SkillMd {
                path: path.display().to_string(),
                detail: "unterminated frontmatter (no closing `---`)".to_string(),
            });
        }
    };

    #[derive(serde::Deserialize)]
    struct Frontmatter {
        name: Option<String>,
        description: Option<String>,
        keywords: Option<Vec<String>>,
    }
    let fm: Frontmatter =
        serde_yaml::from_str(frontmatter).map_err(|e| CognitiveError::SkillMd {
            path: path.display().to_string(),
            detail: format!("frontmatter is not valid YAML: {e}"),
        })?;

    let content = body.trim_start_matches('\n').trim_end().to_string();
    if content.is_empty() {
        return Err(CognitiveError::SkillMd {
            path: path.display().to_string(),
            detail: "empty body — a skill must carry instructions".to_string(),
        });
    }
    Ok(ParsedSkillMd {
        name: fm.name.unwrap_or_default(),
        description: fm.description,
        keywords: fm.keywords.unwrap_or_default(),
        content,
    })
}

/// Discover and load every SKILL.md skill under `root`, fail closed:
/// the first malformed skill names its file and stops the load (a
/// partial skill set that never names what it dropped is the vacuous
/// pass this crate's discipline exists to prevent).
pub fn load_skill_md_checked(root: &Path) -> Result<Vec<SkillCard>, CognitiveError> {
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        // An absent root is the S2 vanilla state (no skills
        // configured), not an error — an empty source, exactly like
        // an empty ForgeService.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut cards = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let skill_md = dir.join("SKILL.md");
        if !skill_md.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&skill_md).map_err(|e| CognitiveError::SkillMd {
            path: skill_md.display().to_string(),
            detail: format!("unreadable: {e}"),
        })?;
        let parsed = parse_skill_md(&skill_md, &text)?;
        let dir_name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let name = if parsed.name.is_empty() {
            dir_name.clone()
        } else if parsed.name != dir_name {
            return Err(CognitiveError::SkillMd {
                path: skill_md.display().to_string(),
                detail: format!(
                    "frontmatter name {:?} disagrees with directory name {:?} — \
                     rename one (a silent rename is a skill the catalog \
                     cannot address)",
                    parsed.name, dir_name
                ),
            });
        } else {
            parsed.name
        };
        let keywords = if parsed.keywords.is_empty() {
            parsed
                .description
                .as_deref()
                .map(|d| {
                    d.split_whitespace()
                        .map(|w| {
                            w.trim_matches(|c: char| !c.is_alphanumeric())
                                .to_lowercase()
                        })
                        .filter(|w| !w.is_empty())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        } else {
            parsed.keywords
        };
        cards.push(SkillCard {
            name,
            keywords,
            description: parsed.description,
            content: parsed.content,
        });
    }
    cards.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_skill(root: &Path, dir: &str, frontmatter: &str, body: &str) {
        let dir = root.join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("SKILL.md"),
            format!("---\n{frontmatter}---\n{body}"),
        )
        .unwrap();
    }

    #[test]
    fn discovers_skills_and_maps_the_open_code_shape() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(
            tmp.path(),
            "git-discipline",
            "name: git-discipline\ndescription: Never rewrite history; commit -s through the gates.\n",
            "Run the gates before committing. Never force a landing.",
        );
        write_skill(
            tmp.path(),
            "unnamed",
            "description: frontmatter name omitted; directory name wins.\n",
            "The dir name is the skill id.",
        );
        let cards = load_skill_md_checked(tmp.path()).unwrap();
        assert_eq!(cards.len(), 2);

        let named = cards.iter().find(|c| c.name == "git-discipline").unwrap();
        assert!(named.content.contains("Never force a landing"));
        assert_eq!(
            named.description.as_deref(),
            Some("Never rewrite history; commit -s through the gates.")
        );
        // keywords derived from the description's own words
        assert!(named.keywords.contains(&"rewrite".to_string()));

        let fallback = cards.iter().find(|c| c.name == "unnamed").unwrap();
        assert!(fallback.content.contains("dir name"));
    }

    #[test]
    fn frontmatter_name_must_agree_with_the_directory() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(
            tmp.path(),
            "skill-a",
            "name: skill-b\n",
            "A renamed skill is a skill the catalog cannot address.",
        );
        let err = load_skill_md_checked(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("skill-a"), "{err}");
        assert!(err.to_string().contains("disagrees"), "{err}");
    }

    #[test]
    fn malformed_frontmatter_fails_closed_naming_the_file() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "broken", "name: [unclosed\n", "body");
        let err = load_skill_md_checked(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("broken/SKILL.md"), "{err}");
    }

    #[test]
    fn missing_frontmatter_is_an_error_not_a_body_only_card() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("bare");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "Just a body, no frontmatter.").unwrap();
        let err = load_skill_md_checked(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("frontmatter"), "{err}");
    }

    #[test]
    fn empty_body_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "hollow", "name: hollow\n", "   \n");
        let err = load_skill_md_checked(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("empty body"), "{err}");
    }

    #[test]
    fn absent_root_is_an_empty_source_not_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let cards = load_skill_md_checked(&tmp.path().join("no-such-root")).unwrap();
        assert!(cards.is_empty());
    }

    #[test]
    fn non_skill_directories_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("not-a-skill")).unwrap();
        std::fs::write(tmp.path().join("README.md"), "not a skill").unwrap();
        write_skill(tmp.path(), "real", "name: real\n", "body");
        let cards = load_skill_md_checked(tmp.path()).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "real");
    }

    #[test]
    fn the_source_trait_yields_the_checked_cards() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "one", "name: one\n", "body one");
        write_skill(tmp.path(), "two", "name: two\n", "body two");
        let source = SkillMdSource::new(tmp.path());
        let cards = source.load();
        assert_eq!(cards.len(), 2);
        assert_eq!(source.name(), "skill-md");
    }

    #[test]
    fn a_malformed_source_yields_zero_cards_fail_closed() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "good", "name: good\n", "good body");
        write_skill(tmp.path(), "bad", "name: [unclosed\n", "bad body");
        // The lossy trait path: zero cards, never a silent partial.
        let cards = SkillMdSource::new(tmp.path()).load();
        assert!(cards.is_empty());
        // The checked path names the file.
        assert!(load_skill_md_checked(tmp.path()).is_err());
    }
}
