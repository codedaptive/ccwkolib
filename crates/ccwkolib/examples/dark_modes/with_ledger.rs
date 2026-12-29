use ccwkolib::{ledger_cut, ledger_open, Answer, CutRequest, MemoryStore, Report, Settings};

pub fn run(paths: &[String], settings: &Settings) -> Vec<String> {
    let mut lines: Vec<String> = paths.iter().map(|path| format!("checked {path}")).collect();
    let mut ledger = match ledger_open(settings, |_| Ok(MemoryStore::default())) {
        Answer::Done(ledger) => ledger,
        Answer::Refused(refusal) => {
            lines.push(format!("ledger refused: {}", refusal.rule));
            return lines;
        }
        Answer::StoreFailed(error) => {
            lines.push(format!("ledger store failed: {}", error.reason));
            return lines;
        }
        Answer::Disabled | Answer::NotFound => return lines,
    };
    let request = CutRequest {
        id: "example-1".to_string(),
        group: "example".to_string(),
        parent: None,
        dependencies: vec![],
        attempt_of: None,
        goal: Some("show the ledger".to_string()),
        done_when: Some("the example ran".to_string()),
        declared_paths: paths.to_vec(),
        partners: None,
        folder: None,
    };
    let report = Report {
        at: "2026-12-25T00:00:00Z".to_string(),
        actor: "example".to_string(),
        evidence: Vec::new(),
    };
    match ledger_cut(&mut ledger, request, report) {
        Answer::Done(order) => lines.push(format!("work order {} cut", order.id)),
        Answer::Refused(refusal) => lines.push(format!("ledger refused: {}", refusal.rule)),
        Answer::StoreFailed(error) => lines.push(format!("ledger store failed: {}", error.reason)),
        Answer::Disabled | Answer::NotFound => {}
    }
    lines
}
