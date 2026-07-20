use aurora_core::error::Result;
use std::fs;
use std::path::Path;

pub fn copy_file(src: &Path, dest_dir: &Path) -> Result<()> {
    let file_name = src.file_name().unwrap();
    let dest_path = dest_dir.join(file_name);

    if src.is_dir() {
        copy_dir_recursive(src, &dest_path)?
    } else {
        fs::copy(src, &dest_path)?;
    }

    Ok(())
}

pub fn delete_file(path: &Path) -> Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name();
        let dest_path = dest.join(&file_name);

        if path.is_dir() {
            copy_dir_recursive(&path, &dest_path)?
        } else {
            fs::copy(&path, &dest_path)?;
        }
    }

    Ok(())
}
