const COMMANDS: &[&str] = &["sniff", "drive_login", "window_insets"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
