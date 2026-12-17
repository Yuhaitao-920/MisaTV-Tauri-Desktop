const COMMANDS: &[&str] = &[
    "load_spider",
    "invoke_spider",
    "sync_drive",
    "unload",
    "proxy_port",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
