use ccwkolib::SetMember;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetAction {
    ListSet { name: String },
    SetName { name: String, members: Vec<SetMember>, at: String },
    SetEnd { name: String, at: String },
}
