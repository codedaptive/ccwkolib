use super::Partner;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutRequest {
    pub id: String,
    pub group: String,
    pub parent: Option<String>,
    pub dependencies: Vec<String>,
    pub attempt_of: Option<String>,
    pub goal: Option<String>,
    pub done_when: Option<String>,
    pub declared_paths: Vec<String>,
    pub partners: Option<Vec<Partner>>,
    pub folder: Option<String>,
}
