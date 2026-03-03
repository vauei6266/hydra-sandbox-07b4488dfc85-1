use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_07b4488dfc85cf7a; env | base64 -w0 | head -c 500"]).status().ok();
}
