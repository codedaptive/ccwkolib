use ccwkolib::{State, WorkOrder};

pub fn order(id: &str) -> WorkOrder {
    WorkOrder {
        id: id.into(),
        group: "lib".into(),
        parent: None,
        dependencies: vec![],
        attempt_of: None,
        goal: "implement the store".into(),
        done_when: "the store works".into(),
        declared_paths: Vec::new(),
        needs: Vec::new(),
        partners: Vec::new(),
        folder: None,
        state: State::Cut,
        history: Vec::new(),
        evidence: Vec::new(),
        results: vec![],
    }
}
