fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new()
                .commands(&["get_runtime_status", "get_local_storage_status"]),
        ),
    )
    .expect("Tauri build configuration failed");
}
