const COMMANDS: &[&str] = &[
    "create",
    "load_file",
    "play",
    "pause",
    "seek",
    "set_rate",
    "set_volume",
    "set_orientation",
    "destroy",
    "get_state",
    "get_property",
    "set_property",
    "tracks",
    "select_track",
    "add_subtitle",
    "screenshot",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
