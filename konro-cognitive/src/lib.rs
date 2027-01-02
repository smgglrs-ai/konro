#![warn(missing_docs)]
//! konro-cognitive: Cognitive core for AI agent identity.
//!
//! Loads persona, directive, and heuristic YAML files from a cognitive
//! core directory, then assembles them into structured prompts via the
//! Weaver. Compatible with the the original Python prototype cognitive core format.
//!
//! # The S2 contract (owner ruling, 2026-12-30)
//!
//! "Personas are like agent definition in OpenCode. Konro should
//! always have it with no persona used by default (vanilla model)."
//!
//! This crate IS the always-present substrate: consumers keep it as a
//! required dependency, and the DEFAULT configuration uses NO persona
//! — the vanilla model. Two consequences, both load-bearing:
//!
//! - **Opt-in resolution**: a persona takes effect only when
//!   explicitly requested (a config key, a request field, a CLI
//!   flag). `assemble()` on an unknown persona fails with
//!   [`CognitiveError::PersonaNotFound`]; consumers must surface
//!   that failure, never silently fall back to a persona-less
//!   prompt (fail closed — a request that names a persona is
//!   configuration intent).
//! - **Vanilla is a valid state**: an empty [`ForgeService`] is not
//!   an error condition — it is the default deployment. Every named
//!   persona is unresolvable against it, which is exactly the
//!   fail-closed case, not a demotion.
//!
//! # Quick start
//!
//! ```rust,no_run
//! use konro_cognitive::{ForgeService, assemble};
//! use std::path::Path;
//!
//! // Fails closed if checksums.sha256 is missing — generate it with
//! // generate_checksums(), or use load_allow_unsigned() to skip
//! // integrity verification.
//! let forge = ForgeService::load(Path::new("cognitive_core")).unwrap();
//! let output = assemble(&forge, "developer", "Fix the login bug", None, None).unwrap();
//! println!("{}", output.system_prompt());
//! ```

pub mod bridge;
pub mod budget;
mod commands;
mod error;
pub mod evolution;
pub mod fast_path;
mod forge;
pub mod skill_lifecycle;
pub mod skill_md;
pub mod skill_pipeline;
mod types;
mod weaver;

pub use budget::{
    CompactionStrategy, CompressionPolicy, ContextBudget, FlowPhase, apply_compaction,
    compact_history, estimate_tokens, recommended_strategy, truncate_to_budget,
};
pub use commands::{ARGUMENTS_TOKEN, CommandSpec, Commands, load_commands};
pub use error::CognitiveError;
pub use evolution::{TraitStore, TraitVector};
pub use forge::{
    ForgeService, Severity, SpecializationMeta, ValidationFinding, generate_checksums,
};
pub use skill_lifecycle::{
    Skill, SkillError, SkillMemoryEntry, SkillOutcome, SkillRegistry, SkillTest, TestStatus,
    validate_skill,
};
pub use skill_pipeline::{DirectorySource, SkillPipeline, SkillSource};
pub use types::{
    Directive, Example, Facet, HeuristicModule, HeuristicRef, InjectPosition, McpPersonaSource,
    McpPromptRef, Persona, Reference, ResolvedPrompt, Scope, SkillCard, Specialization,
};
pub use weaver::{
    WeaverOutput, assemble, assemble_full, assemble_with_phase, format_skill_cards,
    load_skill_cards, select_skill_cards,
};
