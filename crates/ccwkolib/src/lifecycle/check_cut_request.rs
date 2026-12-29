use super::{check_id, require_report, CutRequest, Refusal, Report};
use crate::scope::{check_paths, clean_path};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CheckedCut {
    pub(super) goal: String,
    pub(super) done_when: String,
    pub(super) declared_paths: Vec<String>,
}

pub(crate) fn check_cut_request(
    request: &CutRequest,
    report: &Report,
) -> Result<CheckedCut, Refusal> {
    require_report(report)?;
    check_id(&request.id)?;
    if !request.dependencies.is_empty() {
        let mut edge_ids = request.parent.iter().chain(&request.dependencies);
        edge_ids.try_for_each(|id| check_id(id))?;
    }
    Ok(CheckedCut {
        goal: required_text(request.goal.as_deref(), "goal")?,
        done_when: required_text(request.done_when.as_deref(), "done_when")?,
        declared_paths: clean_declared(&request.declared_paths)?,
    })
}

fn required_text(text: Option<&str>, field: &str) -> Result<String, Refusal> {
    text.filter(|text| !text.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| Refusal {
            rule: "missing-goal-or-done".to_string(),
            reason: format!("{field} is missing or blank"),
        })
}

fn clean_declared(paths: &[String]) -> Result<Vec<String>, Refusal> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    check_paths(paths, clean_path).map_err(|refused| {
        let reasons: Vec<String> = refused.into_iter().map(|path| path.reason).collect();
        Refusal {
            rule: "bad-path".to_string(),
            reason: reasons.join("; "),
        }
    })
}
