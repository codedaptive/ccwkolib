use super::NeedEntry;

pub fn gaps(declared: &[String], needs: &[NeedEntry]) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for need in needs {
        if !declared.contains(&need.path) && !missing.contains(&need.path) {
            missing.push(need.path.clone());
        }
    }
    missing
}
