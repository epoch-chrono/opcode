use clap::Parser;

mod checkpoint;
mod claude_binary;
mod claude_config;
mod commands;
mod process;
mod web_server;

#[derive(Parser)]
#[command(name = "opcode-web")]
#[command(about = "Opcode Web Server - Access Opcode from your phone")]
struct Args {
    /// Port to run the web server on
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// Host to bind to. Loopback by default; use 0.0.0.0 to expose it on the network
    #[arg(short = 'H', long, default_value = "127.0.0.1")]
    host: String,

    /// Access token required on every request. Generated and printed when omitted
    #[arg(long, env = "OPCODE_WEB_TOKEN")]
    token: Option<String>,

    /// Let authenticated clients run Claude tools unattended, in any directory
    #[arg(long, env = "OPCODE_WEB_DANGEROUSLY_SKIP_PERMISSIONS")]
    dangerously_skip_permissions: bool,
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let args = Args::parse();

    // The web binary takes its configuration directory from the environment and
    // nothing else — no database, no profile discovery, no selector. Letting a
    // remote client choose a profile would let it choose which credentials to
    // spend; see ADR-0002 and ADR-0004.
    claude_config::init(None);

    println!("🚀 Starting Opcode Web Server...");

    let config = web_server::WebServerConfig {
        host: args.host,
        port: args.port,
        token: args.token,
        skip_permissions: args.dangerously_skip_permissions,
    };

    if let Err(e) = web_server::start_web_mode(config).await {
        eprintln!("❌ Failed to start web server: {}", e);
        std::process::exit(1);
    }
}
