use super::{evidence_missing, Refusal, Report};

pub(crate) fn require_report(report: &Report) -> Result<(), Refusal> {
    if report.at.trim().is_empty() || report.actor.trim().is_empty() {
        return Err(evidence_missing("the report has no time or no actor"));
    }
    if !is_utc_instant(report.at.as_bytes()) {
        return Err(Refusal {
            rule: "bad-time".to_string(),
            reason: format!("the report time {:?} is not in the form YYYY-MM-DDTHH:MM:SSZ", report.at),
        });
    }
    Ok(())
}

fn is_utc_instant(at: &[u8]) -> bool {
    let shaped = at.len() == 20
        && at.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return false;
    }
    let number = |start: usize, end: usize| {
        at[start..end].iter().fold(0, |value, digit| value * 10 + u32::from(digit - b'0'))
    };
    (1..=days_in_month(number(0, 4), number(5, 7))).contains(&number(8, 10))
        && number(11, 13) < 24
        && number(14, 16) < 60
        && number(17, 19) < 60
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        _ => 0,
    }
}
