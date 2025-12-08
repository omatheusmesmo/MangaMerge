use std::fs;
use std::path::PathBuf;

pub type AppResult<T> = Result<T, String>;

pub fn read_chapters(input_dir: &PathBuf) -> AppResult<Vec<PathBuf>> {
    if !input_dir.exists() {
        return Err(format!("Error: Input directory not found: {:?}", input_dir));
    }
    if !input_dir.is_dir() {
        return Err(format!("Error: Path is not a directory: {:?}", input_dir));
    }

    let mut chapter_paths = Vec::new();

    for entry in
        fs::read_dir(input_dir).map_err(|e| format!("Failed to read directory contents: {}", e))?
    {
        let entry = entry.map_err(|e| format!("Failed to get directory entry: {}", e))?;

        let path = entry.path();

        if path.is_file() {
            chapter_paths.push(path);
        }
    }

    Ok(chapter_paths)
}

pub fn get_file_size(path: &PathBuf) -> AppResult<u64> {
    let metadata =
        fs::metadata(path).map_err(|e| format!("Failed to read metadata for {:?}: {}", path, e))?;
    Ok(metadata.len())
}
