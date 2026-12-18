//! State normalization for `session/attach` (F-32/F-37).
//!
//! Rex keeps what a program reports through the Program Status Protocol
//! (OSC 7501: `idle` / `working` / `done` / `blocked` / `error`), and Claude
//! Code reports it (measured on Claude Code 2.1.353). It is mapped to
//! totsuka's [`AgentState`] only to tell recovery what a re-attached agent is
//! doing. Task **completion** does not flow through here: it is reported by
//! the agent's hooks (`hook_completion`), and the state stream is an exit
//! deadman — the same split as the herdr and orca plugins (#131).

use plugin_protocol::methods::AgentState;

/// Map a Rex program status `state` to the totsuka normalized state. Anything
/// unrecognized holds `previous`.
pub fn map_rex_state(state: &str, previous: AgentState) -> AgentState {
    match state {
        "working" => AgentState::Running,
        // `blocked` carries `kind` = permission | question | auth: all wait on
        // a human.
        "blocked" => AgentState::WaitingInput,
        "done" => AgentState::Done,
        "idle" => AgentState::Idle,
        "error" => AgentState::Failed,
        _ => previous,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_program_status_states() {
        let prev = AgentState::Running;
        assert_eq!(map_rex_state("working", prev), AgentState::Running);
        assert_eq!(map_rex_state("blocked", prev), AgentState::WaitingInput);
        assert_eq!(map_rex_state("done", prev), AgentState::Done);
        assert_eq!(map_rex_state("idle", prev), AgentState::Idle);
        assert_eq!(map_rex_state("error", prev), AgentState::Failed);
        assert_eq!(map_rex_state("clear", prev), AgentState::Running);
    }
}
