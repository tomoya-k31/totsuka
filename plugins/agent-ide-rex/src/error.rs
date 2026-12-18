//! Errors from driving the rex CLI.

/// An error running or interpreting a `rex` CLI invocation.
#[derive(Debug, thiserror::Error)]
pub enum RexError {
    /// The `rex` binary could not be spawned (not installed / wrong path).
    #[error(
        "cannot run the rex CLI (`{bin}`) → is Rex installed? `rex` is not on PATH by default: \
         set `rex_bin` in `[rex]` of config.toml to its absolute path: {source}"
    )]
    Spawn {
        /// The binary we tried to run.
        bin: String,
        /// The underlying I/O error.
        source: std::io::Error,
    },
    /// One invocation outlived its deadline and was killed.
    #[error("`rex {0}` timed out → is the Rex server running? (`rex server status`)")]
    Timeout(String),
    /// rex exited 3: the session or block it was pointed at does not exist.
    #[error("rex: not found: {0}")]
    NotFound(String),
    /// rex exited 4: the Rex server could not be reached.
    #[error("the Rex server is not reachable → start the Rex app: {0}")]
    Unreachable(String),
    /// rex exited non-zero for any other reason.
    #[error("rex exited with code {code}: {stderr}")]
    Failed {
        /// Process exit code (or -1 if terminated by signal).
        code: i32,
        /// Captured stderr (truncated).
        stderr: String,
    },
    /// The `--json` output could not be parsed.
    #[error("rex --json output was not valid JSON: {0}")]
    InvalidJson(String),
    /// The output was valid JSON but not the shape we expected.
    #[error("rex returned an unexpected response: {0}")]
    InvalidResponse(String),
    /// `task/dispatch` arrived without a `tool_launch` (see the herdr plugin's
    /// identical error, #411).
    #[error(
        "task/dispatch carried no `tool_launch`: this plugin launches exactly the argv the \
         Orchestrator resolves and has no local fallback, so there is nothing to launch. This \
         is an Orchestrator-side tool resolution failure — check `[tools]` / `default_tool`."
    )]
    MissingToolLaunch,
    /// The launch env could not be handed to the terminal through its FIFO
    /// (#744) — the agent was not started without it.
    #[error("cannot hand the launch env to the Rex terminal: {0}")]
    EnvHandoff(String),
    /// The resumed session could not be brought back (→ `SESSION_UNRESUMABLE`).
    #[error("the agent session could not be resumed: {0}")]
    SessionUnresumable(String),
}

impl From<plugin_sdk::env_handoff::HandoffError> for RexError {
    fn from(e: plugin_sdk::env_handoff::HandoffError) -> Self {
        RexError::EnvHandoff(e.0)
    }
}

impl RexError {
    /// Whether the session or block no longer exists (rex's exit status 3).
    pub fn is_missing(&self) -> bool {
        matches!(self, RexError::NotFound(_))
    }
}
