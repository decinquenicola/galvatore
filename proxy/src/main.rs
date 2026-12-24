use std::process::ExitCode;

fn main() -> ExitCode {
    // stdout is reserved for the MCP channel, so messages go to stderr.
    eprintln!("galvatore-proxy: not implemented yet");
    ExitCode::FAILURE
}
