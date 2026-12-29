use std::collections::BTreeMap;

use super::{CorrectionDecision, CorrectionDisposition, CorrectionRequest, RejectionEntry};

struct Submission<'a> {
    ordinal: u64,
    revision: &'a str,
    saved: Option<CorrectionDisposition>,
}

pub fn decide_correction(request: &CorrectionRequest) -> Result<CorrectionDecision, String> {
    if request.threshold == 0 {
        return Err("threshold is not positive".into());
    }
    require_identity("root", &request.root)?;
    require_identity("submission_id", &request.submission_id)?;
    require_identity("revision", &request.revision)?;
    let submissions = read_history(&request.history)?;
    let current = submissions.get(request.submission_id.as_str());
    if current.is_some_and(|known| known.revision != request.revision) {
        return Err(two_revisions(&request.submission_id));
    }
    let number = current.map_or(submissions.len() as u64 + 1, |known| known.ordinal);
    let saved = current.and_then(|known| known.saved);
    let disposition = saved.unwrap_or(if number >= request.threshold {
        CorrectionDisposition::Refer
    } else {
        CorrectionDisposition::Issue
    });
    Ok(CorrectionDecision {
        number,
        successor: format!("{}-{number:02}", request.root),
        disposition,
        replay: saved.is_some(),
    })
}

fn read_history(history: &[RejectionEntry]) -> Result<BTreeMap<&str, Submission<'_>>, String> {
    let mut submissions = BTreeMap::new();
    for entry in history {
        require_identity("submission_id", &entry.submission_id)?;
        require_identity("revision", &entry.revision)?;
        let next = submissions.len() as u64 + 1;
        let known = submissions
            .entry(entry.submission_id.as_str())
            .or_insert(Submission {
                ordinal: next,
                revision: &entry.revision,
                saved: None,
            });
        if known.revision != entry.revision {
            return Err(two_revisions(&entry.submission_id));
        }
        read_saved(known, entry)?;
    }
    Ok(submissions)
}

fn read_saved(known: &mut Submission, entry: &RejectionEntry) -> Result<(), String> {
    let id = &entry.submission_id;
    let (number, disposition) = match (entry.number, entry.disposition) {
        (None, None) => return Ok(()),
        (Some(number), Some(disposition)) => (number, disposition),
        _ => return Err(format!("submission {id:?} has half a saved number and disposition")),
    };
    if number != known.ordinal {
        return Err(format!(
            "submission {id:?} has the saved number {number}, its ordinal is {}",
            known.ordinal
        ));
    }
    match known.saved.replace(disposition) {
        Some(earlier) if earlier != disposition => {
            Err(format!("submission {id:?} has two saved dispositions"))
        }
        _ => Ok(()),
    }
}

fn require_identity(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} is blank"));
    }
    Ok(())
}

fn two_revisions(id: &str) -> String {
    format!("submission {id:?} has two revisions")
}
