use serde_json::{json, Value};

use super::{decode_correction, CorrectionDisposition, CorrectionRequest, RejectionEntry};

fn wire() -> Value {
    json!({"root":"wo","submission_id":"s2","attempt_of":"wo-01","revision":"r2","threshold":4,
        "history":[
            {"submission_id":"s1","revision":"r1","evidence":["f1",{"line":2}],"at":"t1",
                "number":1,"disposition":"issue"},
            {"submission_id":"s2","revision":"r2","evidence":"f2","at":"t2",
                "number":2,"disposition":"refer"},
            {"submission_id":"s2","revision":"r2","evidence":null,"at":"t3"}
        ]})
}

fn entry(
    (id, revision, at): (&str, &str, &str),
    evidence: Value,
    number: Option<u64>,
    disposition: Option<CorrectionDisposition>,
) -> RejectionEntry {
    RejectionEntry {
        submission_id: id.into(),
        revision: revision.into(),
        evidence,
        at: at.into(),
        number,
        disposition,
    }
}

#[test]
fn decode_correction_reads_the_wire() {
    let full = CorrectionRequest {
        root: "wo".into(),
        submission_id: "s2".into(),
        attempt_of: Some("wo-01".into()),
        revision: "r2".into(),
        threshold: 4,
        history: vec![
            entry(
                ("s1", "r1", "t1"),
                json!(["f1", {"line":2}]),
                Some(1),
                Some(CorrectionDisposition::Issue),
            ),
            entry(
                ("s2", "r2", "t2"),
                json!("f2"),
                Some(2),
                Some(CorrectionDisposition::Refer),
            ),
            entry(("s2", "r2", "t3"), Value::Null, None, None),
        ],
    };
    let mut root_order = wire();
    root_order["attempt_of"] = Value::Null;
    for (label, value, expected) in [
        ("every field", wire(), full.clone()),
        ("null attempt_of", root_order, CorrectionRequest { attempt_of: None, ..full }),
    ] {
        assert_eq!(decode_correction(&value.to_string()), Ok(expected), "{label}");
    }
}

#[test]
fn decode_correction_refuses_malformed_input() {
    for (label, pointer, value) in [
        ("number root", "/root", json!(1)),
        ("null submission", "/submission_id", json!(null)),
        ("number attempt_of", "/attempt_of", json!(1)),
        ("text threshold", "/threshold", json!("4")),
        ("negative threshold", "/threshold", json!(-1)),
        ("fraction threshold", "/threshold", json!(4.0)),
        ("object history", "/history", json!({})),
        ("array entry", "/history/0", json!([])),
        ("number at", "/history/0/at", json!(1)),
        ("text number", "/history/0/number", json!("1")),
        ("null number", "/history/0/number", json!(null)),
        ("null disposition", "/history/0/disposition", json!(null)),
        ("unknown disposition", "/history/0/disposition", json!("retire")),
    ] {
        let mut input = wire();
        *input.pointer_mut(pointer).unwrap() = value;
        assert!(decode_correction(&input.to_string()).is_err(), "{label}");
    }
    for (label, pointer, key) in [
        ("no root", "", "root"),
        ("no attempt_of", "", "attempt_of"),
        ("no threshold", "", "threshold"),
        ("no history", "", "history"),
        ("no evidence", "/history/0", "evidence"),
        ("no at", "/history/0", "at"),
    ] {
        let mut input = wire();
        input.pointer_mut(pointer).unwrap().as_object_mut().unwrap().remove(key);
        assert!(decode_correction(&input.to_string()).is_err(), "{label}");
    }
    for (label, pointer) in [("unknown request key", ""), ("unknown entry key", "/history/0")] {
        let mut input = wire();
        input.pointer_mut(pointer).unwrap()["extra"] = json!(1);
        assert!(decode_correction(&input.to_string()).is_err(), "{label}");
    }
    for (label, text) in [
        ("repeated key", wire().to_string().replacen('{', r#"{"root":"two","#, 1)),
        ("trailing text", format!("{} x", wire())),
        ("not an object", "[]".to_owned()),
    ] {
        assert!(decode_correction(&text).is_err(), "{label}");
    }
}
