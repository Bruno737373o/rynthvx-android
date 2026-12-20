#[cfg(not(target_os = "android"))]
pub use rfd_real::*;

#[cfg(target_os = "android")]
pub use android_stub::*;

#[cfg(target_os = "android")]
mod android_stub {
    use std::path::{Path, PathBuf};

    #[derive(Default, Clone)]
    pub struct FileDialog;

    impl FileDialog {
        pub fn new() -> Self { Self }
        pub fn set_title(self, _title: impl Into<String>) -> Self { self }
        pub fn set_file_name(self, _file_name: impl Into<String>) -> Self { self }
        pub fn set_directory(self, _path: impl AsRef<Path>) -> Self { self }
        pub fn add_filter(
            self,
            _name: impl Into<String>,
            _extensions: impl IntoIterator<Item = impl AsRef<str>>,
        ) -> Self {
            self
        }
        pub fn pick_file(self) -> Option<PathBuf> { None }
        pub fn pick_files(self) -> Option<Vec<PathBuf>> { None }
        pub fn pick_folder(self) -> Option<PathBuf> { None }
        pub fn save_file(self) -> Option<PathBuf> { None }
    }

    #[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MessageLevel {
        #[default]
        Info,
        Warning,
        Error,
    }

    #[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MessageButtons {
        #[default]
        Ok,
        OkCancel,
        YesNo,
        YesNoCancel,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MessageDialogResult {
        Yes,
        No,
        Ok,
        Cancel,
        Custom(String),
    }

    #[derive(Default, Clone)]
    pub struct MessageDialog;

    impl MessageDialog {
        pub fn new() -> Self { Self }
        pub fn set_level(self, _level: MessageLevel) -> Self { self }
        pub fn set_title(self, _title: impl Into<String>) -> Self { self }
        pub fn set_description(self, _text: impl Into<String>) -> Self { self }
        pub fn set_buttons(self, _buttons: MessageButtons) -> Self { self }
        pub fn show(self) -> MessageDialogResult { MessageDialogResult::Cancel }
    }
}
