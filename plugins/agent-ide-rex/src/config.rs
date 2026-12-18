//! Plugin settings, deserialized from `InitializeParams.config` — the resolved
//! `[rex]` table of `config.toml` as JSON (F-65, #554).
//!
//! The launch itself is not configured here: the Orchestrator resolves the full
//! argv/env (`tool_launch`, #196) and this plugin runs exactly that in a Rex
//! terminal. What is left is how to reach Rex.

use serde::Deserialize;

/// Rex agent_ide settings.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
#[schemars(extend("x-category" = "rex"))]
#[serde(deny_unknown_fields)]
pub struct RexConfig {
    /// The `rex` executable (name on PATH or absolute path). Rex puts `rex` on
    /// PATH only inside its own terminals, so the default `rex` falls back to
    /// the Mac app's copy when PATH has none.
    #[serde(default = "default_rex_bin")]
    #[schemars(extend(
        "x-title" = "rex command",
        "x-help" = "The rex executable: a name on PATH or an absolute path."
    ))]
    pub rex_bin: String,
    /// The longest a single `rex` invocation may run before it is killed. A
    /// `rex wait` is given its own `--for` on top of this.
    #[serde(default = "default_request_timeout")]
    #[schemars(extend(
        "x-title" = "Request timeout (seconds)",
        "x-help" = "How long one rex command may take."
    ))]
    pub request_timeout_secs: u64,
}

fn default_rex_bin() -> String {
    "rex".to_string()
}
fn default_request_timeout() -> u64 {
    30
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_config_applies_defaults() {
        let cfg: RexConfig = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(cfg.rex_bin, "rex");
        assert_eq!(cfg.request_timeout_secs, 30);
    }

    #[test]
    fn unknown_field_is_rejected() {
        let err =
            serde_json::from_value::<RexConfig>(serde_json::json!({ "typo": 1 })).unwrap_err();
        assert!(err.to_string().contains("typo"), "got {err}");
    }

    /// Every key of `[rex]` carries an `x-title` and `x-help` for the settings
    /// window, and no help states a default (ADR-0113).
    #[test]
    fn every_key_has_title_and_help() {
        let schema = plugin_sdk::config_schema::of::<RexConfig>().schema;
        let missing = plugin_sdk::config_schema::missing_help(&schema);
        assert!(missing.is_empty(), "{}", missing.join("\n"));
        let stated = plugin_sdk::config_schema::help_stating_defaults(&schema);
        assert!(stated.is_empty(), "help states a default: {stated:?}");
        assert!(schema["x-category"].is_string(), "{schema}");
    }
}
