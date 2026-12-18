//! The rex CLI seam: the boundary between the adapter logic and the real
//! `rex` subprocess.
//!
//! [`RexAgent`](crate::agent::RexAgent) is generic over [`RexCli`] so its
//! logic is tested against a fake, while production shells out to `rex`.
//!
//! # What `rex` answers (measured on Rex 1.0.1, API revision 31)
//!
//! A success prints its result on stdout — JSON with `--json` and for every
//! `rex api call` — and exits 0. A failure prints `Error: …` on stderr and
//! exits with a status that says what went wrong: 1 failed, 2 bad command
//! line, **3 not found** (also ambiguous), **4 server unreachable**. Only
//! `rex wait` differs: it exits with the waited-for child's own status, and
//! with `--json` prints the payload that ended the wait on stdout either way.
//! So [`RexCli::run`] hands back the raw [`Output`] and the caller picks the
//! reading: [`Output::json`] for everything but `wait`.

use std::future::Future;
use std::time::Duration;

use serde_json::Value;

use crate::error::RexError;

/// Where the Mac app keeps its CLI. Rex does not put `rex` on PATH outside its
/// own terminals, so a default `rex_bin` that is not found falls back here.
pub const MAC_APP_REX: &str =
    "/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex";

/// One finished `rex` invocation.
#[derive(Debug, Clone, Default)]
pub struct Output {
    /// The exit status (-1 when a signal ended it).
    pub code: i32,
    /// Everything on stdout.
    pub stdout: String,
    /// Everything on stderr.
    pub stderr: String,
}

impl Output {
    /// A successful invocation's stdout, or the error its exit status names.
    pub fn ok(self) -> Result<String, RexError> {
        let stderr = || self.stderr.trim().chars().take(500).collect::<String>();
        match self.code {
            0 => Ok(self.stdout),
            3 => Err(RexError::NotFound(stderr())),
            4 => Err(RexError::Unreachable(stderr())),
            code => Err(RexError::Failed {
                code,
                stderr: stderr(),
            }),
        }
    }

    /// [`ok`](Self::ok), parsed as JSON.
    pub fn json(self) -> Result<Value, RexError> {
        let stdout = self.ok()?;
        serde_json::from_str(&stdout).map_err(|e| RexError::InvalidJson(e.to_string()))
    }
}

/// Runs a `rex` subcommand.
pub trait RexCli: Clone + Send + Sync + 'static {
    /// Run `rex <args>`. `Err` only when the process could not be run at all
    /// or outlived its deadline; a non-zero exit is an [`Output`].
    fn run(&self, args: Vec<String>) -> impl Future<Output = Result<Output, RexError>> + Send;
}

/// The production CLI: spawns the real `rex` binary.
#[derive(Clone)]
pub struct ProcessCli {
    bin: String,
    timeout: Duration,
}

/// Extra time a command that blocks on purpose is given beyond its own
/// `--for`, so rex's own answer arrives before ours fires.
const WAIT_MARGIN: Duration = Duration::from_secs(10);

impl ProcessCli {
    /// A CLI driver invoking `bin` (a program name on PATH or an absolute path),
    /// killing any single invocation that runs longer than `timeout`.
    pub fn new(bin: impl Into<String>, timeout: Duration) -> Self {
        Self {
            bin: bin.into(),
            timeout,
        }
    }

    /// The deadline for one invocation: the configured timeout, stretched for
    /// `rex wait --for <n>s` so the plugin never cuts short a wait it asked for.
    fn deadline_for(&self, args: &[String]) -> Duration {
        let asked = args
            .iter()
            .position(|a| a == "--for")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.strip_suffix('s'))
            .and_then(|v| v.parse::<u64>().ok())
            .map(|secs| Duration::from_secs(secs) + WAIT_MARGIN);
        asked.map_or(self.timeout, |asked| asked.max(self.timeout))
    }

    async fn spawn(&self, bin: &str, args: &[String]) -> std::io::Result<std::process::Output> {
        tokio::process::Command::new(bin)
            .args(args)
            .stdin(std::process::Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
    }
}

impl RexCli for ProcessCli {
    async fn run(&self, args: Vec<String>) -> Result<Output, RexError> {
        let command = args
            .iter()
            .take_while(|a| !a.starts_with('-'))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let run = async {
            match self.spawn(&self.bin, &args).await {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && self.bin == "rex" => {
                    self.spawn(MAC_APP_REX, &args).await
                }
                other => other,
            }
        };
        let output = tokio::time::timeout(self.deadline_for(&args), run)
            .await
            .map_err(|_| RexError::Timeout(command))?
            .map_err(|source| RexError::Spawn {
                bin: self.bin.clone(),
                source,
            })?;
        Ok(Output {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(code: i32, stdout: &str) -> Output {
        Output {
            code,
            stdout: stdout.into(),
            stderr: "Error: block target \"b\" not found".into(),
        }
    }

    #[test]
    fn the_exit_status_names_the_error() {
        assert_eq!(out(0, "{\"a\":1}").json().unwrap()["a"], 1);
        assert!(out(3, "").json().unwrap_err().is_missing());
        assert!(matches!(
            out(4, "").json().unwrap_err(),
            RexError::Unreachable(_)
        ));
        assert!(matches!(
            out(1, "").json().unwrap_err(),
            RexError::Failed { code: 1, .. }
        ));
        assert!(matches!(
            out(0, "not json").json().unwrap_err(),
            RexError::InvalidJson(_)
        ));
    }

    #[test]
    fn a_wait_is_given_its_own_time_plus_a_margin() {
        let cli = ProcessCli::new("rex", Duration::from_secs(30));
        let wait: Vec<String> = ["wait", "b", "--for", "600s"].map(String::from).to_vec();
        assert_eq!(cli.deadline_for(&wait), Duration::from_secs(610));
        let ls: Vec<String> = ["ls", "--json"].map(String::from).to_vec();
        assert_eq!(cli.deadline_for(&ls), Duration::from_secs(30));
    }
}
