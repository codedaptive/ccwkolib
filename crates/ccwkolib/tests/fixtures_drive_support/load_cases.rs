use std::{fs, path::Path};
use serde_json::Value;

pub fn load_cases(path: &Path) -> Vec<Value> {
    let mut files = Vec::new();
    for area in fs::read_dir(path).unwrap() {
        for file in fs::read_dir(area.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|extension| extension == "json") {
                files.push(path);
            }
        }
    }
    files.sort();
    files.into_iter().map(|path| {
        let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(value["name"].as_str(), path.file_stem().and_then(|name| name.to_str()));
        assert_eq!(value["area"].as_str(), path.parent().and_then(|area| area.file_name()).and_then(|area| area.to_str()));
        value
    }).collect()
}
