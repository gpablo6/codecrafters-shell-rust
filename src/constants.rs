pub const VALID_COMMANDS : [&str; 4] = ["exit", "echo", "type", "pwd"];

pub struct ExecutableInfo {
    pub full_path: String,
    pub command: String,
    pub valid: bool,
}
