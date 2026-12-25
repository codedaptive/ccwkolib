use super::{evidence_missing, Refusal};

pub(crate) fn check_time(at: &str) -> Result<(), Refusal> {
    if at.trim().is_empty() {
        return Err(evidence_missing("the time is blank"));
    }
    if !in_fixed_form(at.as_bytes()) {
        return Err(bad_time(format!(
            "the time {at:?} is not in the form YYYY-MM-DDTHH:MM:SSZ"
        )));
    }
    if !names_real_date(at.as_bytes()) {
        return Err(bad_time(format!(
            "the time {at:?} names a date that does not exist"
        )));
    }
    Ok(())
}

fn bad_time(reason: String) -> Refusal {
    Refusal {
        rule: "bad-time".to_string(),
        reason,
    }
}

fn in_fixed_form(at: &[u8]) -> bool {
    at.len() == 20
        && at.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        })
        && number(&at[11..13]) < 24
        && number(&at[14..16]) < 60
        && number(&at[17..19]) < 60
}

fn names_real_date(at: &[u8]) -> bool {
    (1..=days_in_month(number(&at[0..4]), number(&at[5..7]))).contains(&number(&at[8..10]))
}

fn number(digits: &[u8]) -> u32 {
    digits
        .iter()
        .fold(0, |value, digit| value * 10 + u32::from(digit - b'0'))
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
