use crate::{parse_args, Action, Invocation, SetAction};
use ccwkolib::{CutRequest, Partner, Removal, Report, SetMember, TestOutcome};

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|word| word.to_string()).collect()
}

fn blank() -> Report {
    Report { at: String::new(), actor: String::new(), evidence: vec![] }
}

#[test]
fn usage_errors_are_refused() {
    let cases: &[&[&str]] = &[
        &[],
        &["unknown"],
        &["list", "--at", "t"],
        &["show", "a", "--revision", "r"],
        &["join", "a", "--pushed", "r"],
        &["join", "a", "--revision"],
        &["join", "a", "--revision", "--at", "t"],
        &["join", "a", "--revision", "r", "--revision", "r"],
        &["show", "a", "--store", "s", "--store", "s"],
        &["show"],
        &["show", "a", "b"],
        &["list", "a"],
        &["failures", "a"],
        &["zone-test-pass", "a", "--outcome", "maybe"],
        &["cut", "a", "--partner", "{"],
        &["cut", "a", "--partner", "[]"],
        &["cut", "a", "--partner", r#"{"group":"g"}"#],
        &["cut", "a", "--partner", r#"{"group":1,"observed_revision":"r"}"#],
        &["cut", "a", "--partner", r#"{"group":"g","observed_revision":"r","work_order":1}"#],
        &["close", "a"],
        &["close", "a", "--removed", "--kept", "x"],
        &["close", "a", "--kept", "x", "--clean-failed", "e"],
        &["set-name"],
        &["set-name", "pair", "--member", "app"],
        &["set-name", "pair", "--member", "/app-1"],
        &["set-name", "pair", "--member", "app/"],
        &["set-name", "pair", "--actor", "me"],
        &["set-name", "pair", "--evidence", "e"],
        &["set-end"],
        &["set-end", "pair", "--member", "app/app-1"],
        &["set-end", "pair", "--actor", "me"],
        &["list", "--set", "pair", "--set", "pair"],
        &["join", "a", "--set", "pair", "--set", "pair"],
        &["show", "a", "--set", "pair"],
    ];
    for args in cases {
        let reply = parse_args(&words(args)).expect_err(&format!("{args:?}"));
        assert_eq!(reply.code, 2, "{args:?}");
        assert_eq!(reply.body["ok"], false, "{args:?}");
        assert_eq!(reply.body["error"], "usage", "{args:?}");
        assert!(reply.body["reason"].is_string(), "{args:?}");
    }
}

#[test]
fn each_command_parses_its_flags() {
    let id = || "a".to_string();
    let bare_cut = CutRequest {
        id: id(),
        group: String::new(),
        parent: None,
        attempt_of: None,
        goal: None,
        done_when: None,
        declared_paths: vec![],
        partners: None,
        folder: None,
    };
    let full_cut = CutRequest {
        id: id(),
        group: "lib".into(),
        parent: Some("p".into()),
        attempt_of: Some("o".into()),
        goal: Some("g".into()),
        done_when: Some("d".into()),
        declared_paths: vec!["x".into(), "y".into()],
        partners: Some(vec![
            Partner { group: "one".into(), work_order: Some("w".into()), observed_revision: "r1".into() },
            Partner { group: "two".into(), work_order: None, observed_revision: "r2".into() },
        ]),
        folder: Some("f".into()),
    };
    let full_report = Report { at: "t".into(), actor: "me".into(), evidence: vec!["e1".into(), "e2".into()] };
    let cases: Vec<(&[&str], Action)> = vec![
        (&["cut", "a"], Action::Cut { request: bare_cut, report: blank() }),
        (
            &[
                "cut", "--group", "lib", "--goal", "g", "--done-when", "d", "--parent", "p",
                "--attempt-of", "o", "a", "--folder", "f", "--path", "x", "--path", "y",
                "--partner", r#"{"group":"one","work_order":"w","observed_revision":"r1"}"#,
                "--partner", r#"{"group":"two","observed_revision":"r2"}"#,
            ],
            Action::Cut { request: full_cut, report: blank() },
        ),
        (
            &["join", "--evidence", "e1", "--at", "t", "a", "--actor", "me", "--evidence", "e2", "--revision", "r"],
            Action::Join { id: id(), revision: "r".into(), set: None, report: full_report },
        ),
        (&["join", "a"], Action::Join { id: id(), revision: String::new(), set: None, report: blank() }),
        (
            &["join", "a", "--revision", "r", "--set", "pair"],
            Action::Join { id: id(), revision: "r".into(), set: Some("pair".into()), report: blank() },
        ),
        (
            &["zone-test-pass", "a", "--revision", "r"],
            Action::ZoneTestPass { id: id(), revision: "r".into(), outcome: TestOutcome::Passed, report: blank() },
        ),
        (
            &["zone-test-pass", "a", "--outcome", "failed"],
            Action::ZoneTestPass { id: id(), revision: String::new(), outcome: TestOutcome::Failed, report: blank() },
        ),
        (
            &["push-verified", "a", "--pushed", "r1", "--remote", "r2"],
            Action::PushVerified { id: id(), pushed: "r1".into(), remote: "r2".into(), report: blank() },
        ),
        (&["close", "a", "--removed"], Action::Close { id: id(), removal: Removal::Removed, report: blank() }),
        (
            &["close", "a", "--kept", "x", "--kept", "y"],
            Action::Close { id: id(), removal: Removal::Kept(vec!["x".into(), "y".into()]), report: blank() },
        ),
        (
            &["close", "a", "--clean-failed", "busy"],
            Action::Close { id: id(), removal: Removal::Failed { error: "busy".into() }, report: blank() },
        ),
        (&["withdraw", "a", "--reason", "why"], Action::Withdraw { id: id(), reason: "why".into(), report: blank() }),
        (&["need", "a"], Action::Need { id: id(), paths: vec![], report: blank() }),
        (
            &["need", "a", "--path", "x", "--path", "y"],
            Action::Need { id: id(), paths: vec!["x".into(), "y".into()], report: blank() },
        ),
        (
            &["fail-landing", "a", "--detail", "conflict"],
            Action::FailLanding { id: id(), detail: "conflict".into(), report: blank() },
        ),
        (&["show", "a"], Action::Show { id: id() }),
        (&["list"], Action::List),
        (&["list", "--set", "pair"], Action::Set(SetAction::ListSet { name: "pair".into() })),
        (
            &["set-name", "--member", "web/web-1", "pair", "--at", "t", "--member", "app/x/y"],
            Action::Set(SetAction::SetName {
                name: "pair".into(),
                members: vec![
                    SetMember { group: "web".into(), work_order: "web-1".into(), released_at: None },
                    SetMember { group: "app".into(), work_order: "x/y".into(), released_at: None },
                ],
                at: "t".into(),
            }),
        ),
        (
            &["set-name", "pair"],
            Action::Set(SetAction::SetName { name: "pair".into(), members: vec![], at: String::new() }),
        ),
        (
            &["set-end", "pair", "--at", "t"],
            Action::Set(SetAction::SetEnd { name: "pair".into(), at: "t".into() }),
        ),
        (&["failures"], Action::Failures),
    ];
    for (args, action) in cases {
        let plain = Invocation { store: None, action: action.clone() };
        assert_eq!(parse_args(&words(args)), Ok(plain), "{args:?}");
        let mut stored = words(args);
        stored.extend(words(&["--json", "--store", "s"]));
        let named = Invocation { store: Some("s".into()), action };
        assert_eq!(parse_args(&stored), Ok(named), "{args:?} with a store");
    }
}

#[test]
fn bad_member_reason_names_the_value() {
    let reply = parse_args(&words(&["set-name", "pair", "--member", "app"])).unwrap_err();
    assert_eq!(reply.body["reason"], "--member is <group>/<work_order>, not app");
}
