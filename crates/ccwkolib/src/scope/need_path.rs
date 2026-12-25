use super::{clean_path, PathRefusal};

pub fn need_path(path: &str) -> Result<String, PathRefusal> {
    let clean = clean_path(path)?;
    if clean == "." {
        return Err(PathRefusal {
            path: path.to_string(),
            reason: format!(
                "need path {path:?} is the whole tree: a need names a path inside the tree"
            ),
        });
    }
    Ok(clean)
}
