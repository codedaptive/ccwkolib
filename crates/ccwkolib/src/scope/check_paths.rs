use super::PathRefusal;

pub fn check_paths(
    paths: &[String],
    clean: fn(&str) -> Result<String, PathRefusal>,
) -> Result<Vec<String>, Vec<PathRefusal>> {
    if paths.is_empty() {
        return Err(vec![PathRefusal {
            path: String::new(),
            reason: "no path was given".to_string(),
        }]);
    }
    let mut cleaned = Vec::new();
    let mut refused: Vec<PathRefusal> = Vec::new();
    for path in paths {
        match clean(path) {
            Ok(path) if !cleaned.contains(&path) => cleaned.push(path),
            Err(refusal) if !refused.iter().any(|seen| seen.path == *path) => refused.push(refusal),
            _ => {}
        }
    }
    if refused.is_empty() {
        Ok(cleaned)
    } else {
        Err(refused)
    }
}
