//! Turning the Orchestrator's resolved launch (`tool_launch`, #196) into the
//! one string `orca terminal create --command` accepts.
//!
//! # What orca does with `--command` (measured on orca 1.4.205)
//!
//! It **types the text into the terminal's interactive shell**, the operator's
//! login shell with their rc files. It does not exec it. Two consequences
//! shape the string built here:
//!
//! - **Everything is quoted.** The argv arrives as opaque values (hook
//!   settings paths, a `--resume` id) and must reach the
//!   program byte for byte, so each word is single-quoted. `'…'\''…'` is the
//!   one quoting form sh, bash, zsh and fish all read the same way.
//! - **It starts with `exec`.** Typed as-is, the command runs *under* the shell
//!   and the shell stays when it exits — so `terminal wait --for exit` would
//!   never fire and the state stream's deadman would be blind. `exec` replaces
//!   the shell, so the terminal's life is the agent's life (measured: an
//!   `exec`ed process exiting ends the terminal; a plain one leaves the prompt).
//!
//! **The env is never typed** (#744). `terminal create` takes no env, and an
//! `env K=V …` prefix put every value (the hook token, the prompt context,
//! `env_file` secrets) on the screen and in the scrollback. The env goes
//! through a FIFO instead ([`plugin_sdk::env_handoff`]), and the typed text
//! only reads it — `exec` followed by the SDK's
//! [`reader_argv`], quoted word by word.

use std::path::Path;

use plugin_sdk::env_handoff::{reader_argv, shell_quote};

/// The `--command` text for launching `program args…`, taking its env from
/// the FIFO at `env_fifo` when there is one.
pub fn launch_command(program: &str, args: &[String], env_fifo: Option<&Path>) -> String {
    let mut words = vec!["exec".to_string()];
    if let Some(fifo) = env_fifo {
        words.extend(reader_argv(fifo).iter().map(|w| shell_quote(w)));
    }
    words.push(shell_quote(program));
    words.extend(args.iter().map(|a| shell_quote(a)));
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugin_sdk::env_handoff::READ_ENV_SCRIPT;

    #[test]
    fn a_fifo_means_only_the_reader_and_the_program_are_typed() {
        let args = vec!["--settings".to_string(), "/p/hooks.json".to_string()];
        assert_eq!(
            launch_command(
                "claude",
                &args,
                Some(Path::new("/run/totsuka/orca-env/1-0"))
            ),
            format!(
                "exec 'sh' '-c' {} 'sh' '/run/totsuka/orca-env/1-0' 'claude' '--settings' \
                 '/p/hooks.json'",
                shell_quote(READ_ENV_SCRIPT)
            )
        );
    }

    #[test]
    fn no_fifo_means_a_bare_exec() {
        assert_eq!(launch_command("codex", &[], None), "exec 'codex'");
    }
}
