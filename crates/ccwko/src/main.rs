use ccwko::{parse_args, run_invocation, usage_reply};
use std::ffi::OsString;

fn main() {
    let args: Result<Vec<String>, OsString> = std::env::args_os()
        .skip(1)
        .map(OsString::into_string)
        .collect();
    let reply = args
        .map_err(|raw| usage_reply(&format!("an argument is not UTF-8 text: {raw:?}")))
        .and_then(|args| parse_args(&args))
        .map_or_else(|refused| refused, run_invocation);
    println!("{}", reply.body);
    std::process::exit(reply.code);
}
