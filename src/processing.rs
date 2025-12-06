use std::path::PathBuf;

#[derive(Debug)]
pub struct Chapter {
    pub number: u32,
    pub path: PathBuf,
}

fn extract_number(path: &PathBuf) -> Option<u32> {
    let file_name = path.file_name()?.to_str()?;

    file_name
        .split(|c: char| !c.is_numeric())
        .find_map(|s| {
            s.parse::<u32>().ok()
        })
}

pub fn sort_chapters(paths: Vec<PathBuf>) -> Vec<Chapter> {
    
    let mut numbered_chapters: Vec<Chapter> = paths
        .into_iter()
        .filter_map(|path|{
            match extract_number(&path){
                Some(number) => Some(Chapter{number, path}),
                None => {
                    eprintln!("Warning: Skipping file with no detectable chapter number: {:?}", path);
                    None
                }
            }
        })
        .collect();

    numbered_chapters.sort_by_key(|chapter| chapter.number);

    numbered_chapters
}
