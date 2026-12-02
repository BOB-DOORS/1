//! Android entry point (NativeActivity). Sets the paths the desktop code
//! expects, unpacks api-dump.json from the APK, then runs the normal editor.
use std::ffi::CString;
use std::io::Read;
use std::sync::OnceLock;

pub static ANDROID_APP: OnceLock<android_activity::AndroidApp> = OnceLock::new();

#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        let _ = std::fs::create_dir_all(&dir);
        std::env::set_var("HOME", &dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join("config"));
        std::env::set_var("XDG_DATA_HOME", dir.join("data"));
        std::env::set_var("XDG_CACHE_HOME", dir.join("cache"));
        std::env::set_var("TMPDIR", dir.join("tmp"));
        for d in ["config", "data", "cache", "tmp"] {
            let _ = std::fs::create_dir_all(dir.join(d));
        }
        if let Ok(name) = CString::new("api-dump.json") {
            if let Some(mut f) = app.asset_manager().open(&name) {
                let mut buf = Vec::new();
                if f.read_to_end(&mut buf).is_ok() {
                    let out = dir.join("api-dump.json");
                    if std::fs::write(&out, &buf).is_ok() {
                        std::env::set_var("RUSTUDIO_API_DUMP", &out);
                    }
                }
            }
        }
    }
    std::env::set_var("RUSTUDIO_NO_UPDATE_CHECK", "1");
    let _ = ANDROID_APP.set(app);
    let _ = crate::run();
}
