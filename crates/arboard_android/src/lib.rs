#[cfg(not(target_os = "android"))]
pub use arboard_real::*;

#[cfg(target_os = "android")]
pub use android_stub::*;

#[cfg(target_os = "android")]
mod android_stub {
    use std::sync::{Mutex, OnceLock};

    static CLIPBOARD: OnceLock<Mutex<String>> = OnceLock::new();

    pub struct Clipboard;

    impl Clipboard {
        pub fn new() -> Result<Self, String> {
            Ok(Self)
        }

        pub fn get_text(&mut self) -> Result<String, String> {
            Ok(CLIPBOARD
                .get_or_init(|| Mutex::new(String::new()))
                .lock()
                .map_err(|e| e.to_string())?
                .clone())
        }

        pub fn set_text(&mut self, text: impl Into<String>) -> Result<(), String> {
            let mut guard = CLIPBOARD
                .get_or_init(|| Mutex::new(String::new()))
                .lock()
                .map_err(|e| e.to_string())?;
            *guard = text.into();
            Ok(())
        }
    }
}
