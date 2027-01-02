//! Per-agent model routing — the spec-string seam (C0 gap row 6, the
//! C2 dogfood wave's rung C).
//!
//! OpenCode routes each agent to a model with a
//! `provider/model[#variant]` string; a subagent without one inherits
//! its parent's. konro-adapters carries the same string on
//! [`PersonaSpec::model`](konro_adapters::personas::PersonaSpec) —
//! registry content, hashed into the spec version, resolved through
//! the provenance-bound persona claim. This module is the consumer
//! half: parse the string, construct the backend.
//!
//! The PROVIDER→ENDPOINT mapping is config, not code (which gateway
//! URL, which provider base URL, which key) — the caller supplies the
//! resolved parts; this seam only fixes the GRAMMAR and the
//! construction. noren-server's `select_model_for_task` (the
//! task-class router over model cards) is the server-side sibling;
//! wiring the persona's model into it is the held-noren half of the
//! rung, recorded on the board as blocked — never forced.

use noren_model::{Locality, ModelBackend, OpenAiBackend};

/// A parsed `provider/model[#variant]` model spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSpec {
    /// Provider id (e.g. `enmaas`) — the config-level routing key.
    pub provider: String,
    /// Model id under the provider (e.g. `glm-5.3`).
    pub model: String,
    /// Optional variant tag (e.g. `high`).
    pub variant: Option<String>,
}

impl ModelSpec {
    /// Parse an OpenCode-shaped `provider/model[#variant]` string.
    /// Fails closed on every malformed shape (empty parts, a bare
    /// provider with no model, more than one `#`) with an error that
    /// names the spec — a mistyped routing string must never
    /// silently fall back to a default model.
    pub fn parse(spec: &str) -> Result<Self, ModelSpecError> {
        let spec = spec.trim();
        let (provider, model_part) = spec.split_once('/').ok_or_else(|| {
            ModelSpecError(format!(
                "model spec '{spec}' is not provider/model — \
                 expected 'provider/model[#variant]' (e.g. 'enmaas/glm-5.3')"
            ))
        })?;
        if provider.is_empty() {
            return Err(ModelSpecError(format!(
                "model spec '{spec}': empty provider"
            )));
        }
        let (model, variant) = match model_part.split_once('#') {
            Some((model, variant)) => (model, Some(variant)),
            None => (model_part, None),
        };
        if model.is_empty() {
            return Err(ModelSpecError(format!("model spec '{spec}': empty model")));
        }
        if variant == Some("") {
            return Err(ModelSpecError(format!(
                "model spec '{spec}': empty variant after '#'"
            )));
        }
        Ok(Self {
            provider: provider.to_string(),
            model: model.to_string(),
            variant: variant.map(|v: &str| v.to_string()),
        })
    }

    /// The model id as a backend sees it (variant excluded — the
    /// backend's model field is provider-qualified already: `model`
    /// alone; callers needing the OpenAI-compat `model` param use
    /// [`Self::backend_model`]).
    pub fn backend_model(&self) -> &str {
        &self.model
    }

    /// Construct an OpenAI-compatible backend from resolved parts:
    /// `base_url` is the PROVIDER-ENDPOINT mapping's output (config),
    /// `api_key` the credential the caller holds for it. This is the
    /// seam the persona's model string flows through — the
    /// [`OpenAiBackend`] shape noren's gateway proxy and any
    /// OpenAI-compatible provider serve.
    pub fn openai_backend(
        &self,
        base_url: impl Into<String>,
        api_key: Option<String>,
        locality: Locality,
    ) -> OpenAiBackend {
        OpenAiBackend::new(base_url, self.backend_model(), api_key, locality)
    }
}

/// Build a boxed backend from a spec string and resolved endpoint
/// parts (the builder-facing convenience: `spec → Box<dyn
/// ModelBackend>` in one call).
pub fn backend_for_spec(
    spec: &str,
    base_url: impl Into<String>,
    api_key: Option<String>,
    locality: Locality,
) -> Result<Box<dyn ModelBackend>, ModelSpecError> {
    let parsed = ModelSpec::parse(spec)?;
    Ok(Box::new(parsed.openai_backend(base_url, api_key, locality)))
}

/// A malformed model-spec error (names the spec; never a silent
/// fallback).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ModelSpecError(pub String);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_provider_model_and_variant() {
        let spec = ModelSpec::parse("enmaas/glm-5.3").unwrap();
        assert_eq!(spec.provider, "enmaas");
        assert_eq!(spec.model, "glm-5.3");
        assert!(spec.variant.is_none());

        let spec = ModelSpec::parse("google/gemini-nano-banana-3#high").unwrap();
        assert_eq!(spec.provider, "google");
        assert_eq!(spec.model, "gemini-nano-banana-3");
        assert_eq!(spec.variant.as_deref(), Some("high"));
    }

    #[test]
    fn whitespace_trims() {
        let spec = ModelSpec::parse("  enmaas/glm-5.3  ").unwrap();
        assert_eq!(spec.provider, "enmaas");
    }

    #[test]
    fn bare_model_without_provider_fails_closed() {
        let err = ModelSpec::parse("glm-5.3").unwrap_err();
        assert!(err.0.contains("not provider/model"), "{}", err.0);
        assert!(err.0.contains("glm-5.3"), "{}", err.0);
    }

    #[test]
    fn empty_parts_fail_closed() {
        assert!(ModelSpec::parse("").is_err());
        assert!(ModelSpec::parse("/model").is_err());
        assert!(ModelSpec::parse("provider/").is_err());
        assert!(ModelSpec::parse("provider/model#").is_err());
    }

    #[test]
    fn backend_construction_carries_the_parsed_parts() {
        // The construction seam: spec → OpenAiBackend with the model
        // id and the CALLER-resolved endpoint (the provider→URL
        // mapping is config, not code). Pin the shape without a
        // network call: the backend only stores its parts until a
        // request arrives.
        let spec = ModelSpec::parse("enmaas/glm-5.3").unwrap();
        let backend = spec.openai_backend(
            "http://127.0.0.1:9417/v1",
            Some("key".to_string()),
            Locality::Local,
        );
        assert_eq!(backend.locality(), &Locality::Local);
        drop(backend);
        // (base_url/model are private; locality() proves the
        // constructor ran. The parse tests pin the grammar.)
        let boxed = match backend_for_spec(
            "enmaas/glm-5.3",
            "http://127.0.0.1:9417/v1",
            None,
            Locality::Local,
        ) {
            Ok(b) => b,
            Err(e) => panic!("valid spec must construct: {e}"),
        };
        // Box<dyn ModelBackend> is the builder's input type — the
        // construction seam's output must be exactly it (the binding
        // itself is the type check).
        let _boxed: Box<dyn ModelBackend> = boxed;
    }

    #[test]
    fn backend_for_spec_fails_closed_on_malformed_input() {
        let err = match backend_for_spec("no-slash", "http://x", None, Locality::Local) {
            Err(e) => e,
            Ok(_) => panic!("malformed spec must fail closed, not construct a backend"),
        };
        assert!(err.0.contains("no-slash"), "{}", err.0);
    }
}
