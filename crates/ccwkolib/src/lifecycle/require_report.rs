use super::{evidence_missing, Refusal, Report};

pub(crate) fn require_report(report: &Report) -> Result<(), Refusal> {
    if report.at.trim().is_empty() || report.actor.trim().is_empty() {
        return Err(evidence_missing("the report has no time or no actor"));
    }
    if !in_fixed_form(report.at.as_bytes()) {
        return Err(Refusal {
            rule: "bad-time".to_string(),
            reason: format!("the report time {:?} is not in the form YYYY-MM-DDTHH:MM:SSZ", report.at),
        });
    }
    Ok(())
}

fn in_fixed_form(at: &[u8]) -> bool {
    if at.len() != 20 {
        return false;
    }
    let separators = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':'), (19, b'Z')];
    if separators.iter().any(|&(index, byte)| at[index] != byte) {
        return false;
    }
    if [0, 1, 2, 3].iter().any(|&index| !at[index].is_ascii_digit()) {
        return false;
    }
    let fields = [(5, 1, 12), (8, 1, 31), (11, 0, 23), (14, 0, 59), (17, 0, 59)];
    fields.iter().all(|&(start, low, high)| {
        let (tens, ones) = (at[start], at[start + 1]);
        tens.is_ascii_digit()
            && ones.is_ascii_digit()
            && (low..=high).contains(&((tens - b'0') * 10 + (ones - b'0')))
    })
}
