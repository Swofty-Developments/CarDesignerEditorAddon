use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::host::Host;

#[derive(Default)]
pub struct Designer {
    pub data_dir: PathBuf,
    pub vanilla: bool,
}

impl Designer {
    fn designs_dir(&self) -> PathBuf {
        self.data_dir.join("designs")
    }

    fn enabled(&self, host: &mut Host) -> Result<Vec<String>, String> {
        let state = host.call("get_state", Value::Null)?;
        Ok(serde_json::from_value(state["on"].clone()).unwrap_or_default())
    }

    pub fn view(&self, host: &mut Host) -> Result<Value, String> {
        let open = json!({ "id": "open", "label": "Open designs folder", "icon": "folder-open" });
        let designs = files(&self.designs_dir());
        if designs.is_empty() {
            return Ok(json!({
                "subtitle": "No designs",
                "body": { "empty": {
                    "title": "No designs",
                    "text": "Put a design in the designs folder.",
                    "action": open
                } }
            }));
        }
        let on = self.enabled(host)?;
        let rows: Vec<Value> = designs
            .iter()
            .map(|name| {
                json!({
                    "id": name,
                    "title": name,
                    "trailing": { "switch": { "id": name, "on": on.contains(name), "enabled": !self.vanilla } }
                })
            })
            .collect();
        Ok(json!({
            "subtitle": format!("{} designs", rows.len()),
            "actions": [open],
            "body": { "list": { "rows": rows, "reorder": false } }
        }))
    }

    pub fn event(&self, host: &mut Host, event: &Value) -> Result<Value, String> {
        if let Some(toggle) = event.get("toggle") {
            let name = toggle["id"].as_str().unwrap_or_default();
            let mut on = self.enabled(host)?;
            on.retain(|n| n != name);
            if toggle["on"] == true {
                on.push(name.to_owned());
            }
            host.call("set_state", json!({ "on": on }))?;
            return Ok(json!("reload"));
        }
        if event["click"]["id"] == "open" {
            let dir = self.designs_dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            return Ok(json!({ "open": dir }));
        }
        Ok(json!("none"))
    }
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_files_in_order_and_skips_folders() {
        let dir = std::env::temp_dir().join(format!("car-designer-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("folder")).unwrap();
        std::fs::write(dir.join("b"), "").unwrap();
        std::fs::write(dir.join("a"), "").unwrap();
        let names = files(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn a_missing_folder_has_no_files() {
        assert!(files(Path::new("does-not-exist")).is_empty());
    }
}
