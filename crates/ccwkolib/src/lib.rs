pub mod scope;

pub use scope::{
    check_paths, clean_path, encode_need_line, need_path, parse_need_log, NeedEntry, NeedLog,
    PathRefusal,
};
