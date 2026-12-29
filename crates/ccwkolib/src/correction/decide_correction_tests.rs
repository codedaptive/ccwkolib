use serde_json::Value;

use super::CorrectionDisposition::{Issue, Refer};
use super::{
    decide_correction, CorrectionDecision, CorrectionDisposition, CorrectionRequest, RejectionEntry,
};

type Saved = (Option<u64>, Option<CorrectionDisposition>);

const UNSAVED: Saved = (None, None);

fn saved(number: u64, disposition: CorrectionDisposition) -> Saved {
    (Some(number), Some(disposition))
}

fn entry(id: &str, revision: &str, (number, disposition): Saved) -> RejectionEntry {
    RejectionEntry {
        submission_id: id.into(),
        revision: revision.into(),
        evidence: Value::Null,
        at: "2026-12-29T10:00:00Z".into(),
        number,
        disposition,
    }
}

fn request(id: &str, threshold: u64, history: Vec<RejectionEntry>) -> CorrectionRequest {
    CorrectionRequest {
        root: "wo".into(),
        submission_id: id.into(),
        attempt_of: None,
        revision: "r".into(),
        threshold,
        history,
    }
}

fn decision(
    number: u64,
    successor: &str,
    disposition: CorrectionDisposition,
    replay: bool,
) -> CorrectionDecision {
    CorrectionDecision {
        number,
        successor: successor.into(),
        disposition,
        replay,
    }
}

#[test]
fn decide_correction_numbers_and_disposes() {
    let three = || {
        vec![
            entry("a", "r", UNSAVED),
            entry("b", "r", UNSAVED),
            entry("c", "r", UNSAVED),
        ]
    };
    for (label, input, expected) in [
        ("first at threshold 4", request("a", 4, vec![]), decision(1, "wo-01", Issue, false)),
        ("first at threshold 1", request("a", 1, vec![]), decision(1, "wo-01", Refer, false)),
        ("third below 4", request("c", 4, three()), decision(3, "wo-03", Issue, false)),
        ("fourth reaches 4", request("d", 4, three()), decision(4, "wo-04", Refer, false)),
        (
            "unsaved earlier keeps its ordinal",
            request("a", 4, three()),
            decision(1, "wo-01", Issue, false),
        ),
        (
            "duplicates count once",
            request(
                "b",
                4,
                vec![
                    entry("a", "r", UNSAVED),
                    entry("a", "r", UNSAVED),
                    entry("b", "r", UNSAVED),
                    entry("b", "r", UNSAVED),
                ],
            ),
            decision(2, "wo-02", Issue, false),
        ),
        (
            "raised threshold keeps referral",
            request("a", 9, vec![entry("a", "r", saved(1, Refer))]),
            decision(1, "wo-01", Refer, true),
        ),
        (
            "lowered threshold keeps issue",
            request(
                "b",
                1,
                vec![entry("a", "r", UNSAVED), entry("b", "r", saved(2, Issue))],
            ),
            decision(2, "wo-02", Issue, true),
        ),
        (
            "pair on a repeat row replays",
            request(
                "a",
                1,
                vec![
                    entry("a", "r", UNSAVED),
                    entry("a", "r", saved(1, Issue)),
                    entry("a", "r", saved(1, Issue)),
                ],
            ),
            decision(1, "wo-01", Issue, true),
        ),
        (
            "another submission's pair is not replayed",
            request("b", 4, vec![entry("a", "r", saved(1, Refer))]),
            decision(2, "wo-02", Issue, false),
        ),
        (
            "suffix in root is not parsed",
            CorrectionRequest { root: "0001343-b-07".into(), ..request("a", 4, vec![]) },
            decision(1, "0001343-b-07-01", Issue, false),
        ),
    ] {
        assert_eq!(decide_correction(&input), Ok(expected), "{label}");
    }
}

#[test]
fn decide_correction_refuses_incoherent_input() {
    let one = |row| request("a", 4, vec![row]);
    for (label, input) in [
        ("zero threshold", request("a", 0, vec![])),
        ("zero threshold on replay", request("a", 0, vec![entry("a", "r", saved(1, Issue))])),
        ("blank root", CorrectionRequest { root: " ".into(), ..request("a", 4, vec![]) }),
        ("blank submission", request("", 4, vec![])),
        ("blank revision", CorrectionRequest { revision: "".into(), ..request("a", 4, vec![]) }),
        ("blank row submission", one(entry(" ", "r", UNSAVED))),
        ("blank row revision", one(entry("b", "", UNSAVED))),
        ("current with another revision", one(entry("a", "other", UNSAVED))),
        (
            "history with two revisions",
            request("a", 4, vec![entry("b", "r", UNSAVED), entry("b", "other", UNSAVED)]),
        ),
        ("number without disposition", one(entry("a", "r", (Some(1), None)))),
        ("disposition without number", one(entry("b", "r", (None, Some(Issue))))),
        ("number past the ordinal", one(entry("a", "r", saved(2, Issue)))),
        (
            "conflicting dispositions",
            request(
                "c",
                4,
                vec![entry("a", "r", saved(1, Issue)), entry("a", "r", saved(1, Refer))],
            ),
        ),
    ] {
        assert!(decide_correction(&input).is_err(), "{label}");
    }
}
