//! Binary entrypoint: the SDK stdio runtime over [`Server`], wrapped in the
//! SDK's `AgentIdeServer`. Protocol traffic is NDJSON on stdout; diagnostics
//! go to stderr. Each request shells out to the `rex` CLI.

use agent_ide_rex::cli::ProcessCli;
use agent_ide_rex::config::RexConfig;
use agent_ide_rex::server::{CliFactory, Server};
use plugin_sdk::AgentIdeServer;

/// Production factory: builds a CLI driver for the configured `rex` binary.
struct ProcessFactory;

impl CliFactory for ProcessFactory {
    type Cli = ProcessCli;
    fn build(&self, config: &RexConfig) -> ProcessCli {
        ProcessCli::new(
            config.rex_bin.clone(),
            std::time::Duration::from_secs(config.request_timeout_secs),
        )
    }
}

#[tokio::main]
async fn main() {
    plugin_sdk::runtime::init_tracing();
    let stdio = plugin_sdk::runtime::stdio();
    let server = AgentIdeServer::new(Server::new(ProcessFactory), stdio.writer.clone());
    plugin_sdk::runtime::serve(server, &stdio).await;
}
