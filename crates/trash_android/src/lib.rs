#[cfg(not(target_os = "android"))]
pub use trash_real::*;

#[cfg(target_os = "android")]
pub fn delete_all<I, T>(paths: I) -> Result<(), std::io::Error>
where
    I: IntoIterator<Item = T>,
    T: AsRef<std::path::Path>,
{
    for path in paths {
        let p = path.as_ref();
        if p.is_dir() {
            std::fs::remove_dir_all(p)?;
        } else if p.exists() {
            std::fs::remove_file(p)?;
        }
    }
    Ok(())
}
