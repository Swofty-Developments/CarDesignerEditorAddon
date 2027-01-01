mod designer;
mod host;

use std::path::PathBuf;

use designer::Designer;
use host::Host;
use serde_json::{Value, json};

const API: u64 = 1;

fn main() {
    let mut host = Host::new();
    let mut designer = Designer::default();
    while let Some(line) = host.read() {
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            eprintln!("not JSON: {line}");
            continue;
        };
        let params = &message["params"];
        let method = message["method"].as_str().unwrap_or_default();
        let Some(id) = message["id"].as_u64() else {
            if method == "profile" {
                designer.vanilla = params["vanilla"] == true;
            }
            continue;
        };
        let result = match method {
            "hello" => {
                designer.data_dir = PathBuf::from(params["data_dir"].as_str().unwrap_or_default());
                designer.vanilla = params["profile"]["vanilla"] == true;
                Ok(json!({ "api": API }))
            }
            "view" => designer.view(&mut host),
            "event" => designer.event(&mut host, &params["event"]),
            other => Err(format!("unknown method {other}")),
        };
        host.send(&match result {
            Ok(result) => json!({ "id": id, "result": result }),
            Err(error) => json!({ "id": id, "error": error }),
        });
    }
}
