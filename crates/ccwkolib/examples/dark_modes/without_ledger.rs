pub fn run(paths: &[String]) -> Vec<String> {
    paths.iter().map(|path| format!("checked {path}")).collect()
}
