use super::PathRefusal;

pub fn clean_path(path: &str) -> Result<String, PathRefusal> {
    if path.contains(['\n', '\r']) {
        return Err(PathRefusal {
            path: path.to_string(),
            reason: format!("path {path:?} has a line break"),
        });
    }
    let clean = path.trim_end_matches('/');
    if clean != "." && clean.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err(PathRefusal {
            path: path.to_string(),
            reason: format!("path {path:?} has a \".\", \"..\" or empty component"),
        });
    }
    Ok(clean.to_string())
}
