use icocraft_core::doc::IconDocument;
use icocraft_mcp::McpRuntime;
use serde_json::Value;
use std::io::{self, BufRead, Write};

fn main() {
    let mut runtime = McpRuntime::new(IconDocument::starter_shield());
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(req) = serde_json::from_str::<Value>(trimmed) {
            let resp = runtime.handle_jsonrpc(&req);
            if let Ok(out) = serde_json::to_string(&resp) {
                let _ = writeln!(stdout, "{out}");
                let _ = stdout.flush();
            }
        }
    }
}
