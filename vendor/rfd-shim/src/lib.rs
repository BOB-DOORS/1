//! `rfd` everywhere except Android, where the desktop dialogs do not exist and
//! every dialog reports "cancelled".
#[cfg(not(target_os = "android"))]
pub use rfd_real::*;

#[cfg(target_os = "android")]
pub use android::*;

#[cfg(target_os = "android")]
mod android {
    use std::path::{Path, PathBuf};

#[derive(Default, Clone)]
pub struct AsyncFileDialog;
pub struct FileHandle(PathBuf);
impl FileHandle {
    pub fn path(&self) -> &Path { &self.0 }
    pub fn file_name(&self) -> String { self.0.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }
}
impl AsyncFileDialog {
    pub fn new() -> Self { Self }
    pub fn add_filter(self, _name: impl Into<String>, _ext: &[impl ToString]) -> Self { self }
    pub fn set_directory<P: AsRef<Path>>(self, _p: P) -> Self { self }
    pub fn set_file_name(self, _n: impl Into<String>) -> Self { self }
    pub fn set_title(self, _t: impl Into<String>) -> Self { self }
    pub async fn pick_file(self) -> Option<FileHandle> { None }
    pub async fn pick_files(self) -> Option<Vec<FileHandle>> { None }
    pub async fn pick_folder(self) -> Option<FileHandle> { None }
    pub async fn save_file(self) -> Option<FileHandle> { None }
}

#[derive(Default)]
pub struct FileDialog;
impl FileDialog {
    pub fn new() -> Self { Self }
    pub fn add_filter(self, _name: impl Into<String>, _ext: &[impl ToString]) -> Self { self }
    pub fn set_directory<P: AsRef<Path>>(self, _p: P) -> Self { self }
    pub fn set_file_name(self, _n: impl Into<String>) -> Self { self }
    pub fn set_title(self, _t: impl Into<String>) -> Self { self }
    pub fn pick_file(self) -> Option<PathBuf> { None }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> { None }
    pub fn pick_folder(self) -> Option<PathBuf> { None }
    pub fn save_file(self) -> Option<PathBuf> { None }
}

#[derive(Clone, Copy)]
pub enum MessageLevel { Info, Warning, Error }
#[derive(Clone, Copy)]
pub enum MessageButtons { Ok, OkCancel, YesNo }
#[derive(Default)]
pub struct MessageDialog;
impl MessageDialog {
    pub fn new() -> Self { Self }
    pub fn set_level(self, _l: MessageLevel) -> Self { self }
    pub fn set_title(self, _t: impl Into<String>) -> Self { self }
    pub fn set_description(self, _d: impl Into<String>) -> Self { self }
    pub fn set_buttons(self, _b: MessageButtons) -> Self { self }
    pub fn show(self) {}
}

}
