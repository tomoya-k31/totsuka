//! `agent-ide-rex`: a totsuka agent_ide plugin that adapts the Orchestrator's
//! JSON-RPC 2.0 plugin protocol (NDJSON, [`plugin_protocol`]) onto the **rex
//! CLI** of [Rex](https://www.superlogical.com/rex/docs/what-is-rex), a
//! terminal multiplexer. Protocol-side it is the herdr and orca plugins' twin —
//! the same methods and capabilities — and the Rex-specific means are hidden
//! inside.
//!
//! # Method mapping ([`agent::RexAgent`])
//!
//! - `task/dispatch`  → `rex api call session.create`, then
//!   `rex run -s <session> --label "totsuka <id>" --cwd <worktree> --
//!   env -u OSC7577_TOKEN <FIFO reader> <tool_launch>`, then
//!   `block.event` paste + `send-key enter` once the agent is ready
//! - `task/cancel` / `session/release` → `rex kill <session>`
//! - `session/attach` → `block.method program_status`
//! - `session/focus`  → `rex focus` + the app's `session.select`
//! - `session/list`   → `rex ls` + `rex block ls` (blocks labelled `totsuka …`)
//! - `diagnostics/snapshot` → `rex capture --trim`
//! - `state/subscribe` → an exit deadman on `rex wait`
//!
//! Completion is hook-based, as under herdr: `tool_launch` carries the hook
//! settings and env, so Claude Code reports it out-of-band (#131).

pub mod agent;
pub mod cli;
pub mod config;
pub mod error;
pub mod server;
pub mod state;
