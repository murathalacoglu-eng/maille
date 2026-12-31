//! `maille-mcp`: how an assistant (Claude, Cursor, VS Code…) reaches Maille. The assistant
//! starts it and speaks MCP on its stdin and stdout; it passes every byte to the running
//! Maille and back, and holds no mail, no sign-in and no MCP logic of its own (the app
//! serves the tools, so a newer spec never needs a newer helper). When Maille isn't
//! running it starts it, in the background. Its own messages go to stderr only: stdout
//! carries the protocol.

#[path = "../mcp/place.rs"]
mod place;
// Only the AppImage's own file is asked for here (`relay::start_maille`).
#[cfg(not(target_os = "macos"))]
#[allow(dead_code)]
#[path = "../program.rs"]
mod program;
#[path = "../mcp/relay.rs"]
mod relay;

fn main() -> std::process::ExitCode {
    relay::run()
}
