use crate::read_text::read_text;
use crate::{usage_reply, Reply};
use ccwkolib::correction::{decide_correction, decode_correction, CorrectionDisposition};
use serde_json::json;

pub(crate) fn correction_reply(input: &str) -> Reply {
    let text = match read_text("--input", input) {
        Ok(text) => text,
        Err(reply) => return reply,
    };
    let decision = match decode_correction(&text).and_then(|request| decide_correction(&request)) {
        Ok(decision) => decision,
        Err(reason) => return usage_reply(&reason),
    };
    let disposition = match decision.disposition {
        CorrectionDisposition::Issue => "issue",
        CorrectionDisposition::Refer => "refer",
    };
    Reply {
        code: 0,
        body: json!({
            "ok": true,
            "number": decision.number,
            "successor": decision.successor,
            "disposition": disposition,
            "replay": decision.replay,
        }),
    }
}
