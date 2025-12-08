use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lopdf::{Document, Object, ObjectId, dictionary};

use crate::file_io::{AppResult, get_file_size};

#[derive(Debug)]
pub struct Chapter {
    pub number: u32,
    pub path: PathBuf,
}

const MAX_VOLUME_SIZE_BYTES: u64 = 199_229_440;

fn extract_number(path: &PathBuf) -> Option<u32> {
    let file_name = path.file_name()?.to_str()?;

    file_name
        .split(|c: char| !c.is_numeric())
        .find_map(|s| s.parse::<u32>().ok())
}

pub fn sort_chapters(paths: Vec<PathBuf>) -> Vec<Chapter> {
    let mut numbered_chapters: Vec<Chapter> = paths
        .into_iter()
        .filter_map(|path| match extract_number(&path) {
            Some(number) => Some(Chapter { number, path }),
            None => {
                eprintln!(
                    "Warning: Skipping file with no detectable chapter number: {:?}",
                    path
                );
                None
            }
        })
        .collect();

    numbered_chapters.sort_by_key(|chapter| chapter.number);

    numbered_chapters
}

pub fn open_pdf_document(chapter_path: &PathBuf) -> AppResult<Document> {
    Document::load(chapter_path)
        .map_err(|e| format!("Failed to load PDF file {:?}: {}", chapter_path, e))
}

fn generate_output_filename(first_chapter_path: &Path, last_chapter_number: u32) -> String {
    let base_name = first_chapter_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("MangaChapter");

    format!("{}- {}.pdf", base_name, last_chapter_number)
}

fn process_chapter_for_merging(
    chapter: &Chapter,
    max_id: &mut u32,
    documents_pages: &mut BTreeMap<ObjectId, Object>,
    documents_objects: &mut BTreeMap<ObjectId, Object>,
    page_ids_for_merged_doc: &mut Vec<ObjectId>,
) -> AppResult<u64> {
    println!("[C.{:04}] Processing...", chapter.number);

    let mut chapter_doc = open_pdf_document(&chapter.path)?;
    let file_size = get_file_size(&chapter.path)?;

    chapter_doc.renumber_objects_with(*max_id);
    *max_id = chapter_doc.max_id + 1;

    for (_, page_object_id) in chapter_doc.get_pages() {
        if let Ok(page_object) = chapter_doc.get_object(page_object_id) {
            documents_pages.insert(page_object_id, page_object.clone());
            page_ids_for_merged_doc.push(page_object_id);
        }
    }

    documents_objects.extend(chapter_doc.objects);

    Ok(file_size)
}

fn finalize_and_save_volume(
    mut merged_document: Document,
    documents_objects: BTreeMap<ObjectId, Object>,
    documents_pages: BTreeMap<ObjectId, Object>,
    page_ids_for_merged_doc: Vec<ObjectId>,
    max_id: u32,
    first_chapter: &Chapter,
    last_chapter_number: u32,
    output_dir: &Path,
) -> AppResult<PathBuf> {
    let page_count = documents_pages.len();

    merged_document.objects.extend(documents_objects);
    merged_document.objects.extend(documents_pages);

    let pages_id = merged_document.new_object_id();
    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids_for_merged_doc.into_iter().map(|id| id.into()).collect::<Vec<_>>(),
        "Count" => page_count as i32,
    };
    merged_document
        .objects
        .insert(pages_id, Object::Dictionary(pages_dict));

    let catalog_id = merged_document.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    };
    merged_document
        .objects
        .insert(catalog_id, Object::Dictionary(catalog_dict));

    merged_document.trailer.set("Root", catalog_id);
    merged_document.max_id = max_id;

    let volume_filename = generate_output_filename(&first_chapter.path, last_chapter_number);
    let output_path = output_dir.join(&volume_filename);

    merged_document
        .save(&output_path)
        .map_err(|e| format!("Failed to save merged PDF to {:?}: {}", output_path, e))?;

    println!("\n VOLUME SAVED: {}", volume_filename);
    Ok(output_path)
}

pub fn merge_chapters(chapters: Vec<Chapter>, output_dir: &Path) -> AppResult<Vec<PathBuf>> {
    let mut volumes_created = Vec::new();
    let mut chapter_index = 0;

    std::fs::create_dir_all(output_dir)
        .map_err(|e| format!("Failed to create output directory {:?}: {}", output_dir, e))?;

    while chapter_index < chapters.len() {
        let mut current_volume_size: u64 = 0;
        let first_chapter_in_volume = &chapters[chapter_index];
        let start_index = chapter_index;

        let mut max_id = 1;
        let mut documents_pages = BTreeMap::new();
        let mut documents_objects = BTreeMap::new();
        let mut page_ids_for_merged_doc = Vec::new();
        let mut last_chapter_number = 0;

        while chapter_index < chapters.len() {
            let chapter = &chapters[chapter_index];

            let file_size = match get_file_size(&chapter.path) {
                Ok(size) => size,
                Err(e) => {
                    eprintln!(
                        "Skipping chapter {}: Failed to read file size: {}",
                        chapter.number, e
                    );
                    chapter_index += 1;
                    continue;
                }
            };

            if chapter_index == start_index
                || current_volume_size + file_size < MAX_VOLUME_SIZE_BYTES
            {
                match process_chapter_for_merging(
                    chapter,
                    &mut max_id,
                    &mut documents_pages,
                    &mut documents_objects,
                    &mut page_ids_for_merged_doc,
                ) {
                    Ok(size) => {
                        current_volume_size += size;
                        last_chapter_number = chapter.number;
                        chapter_index += 1;
                    }
                    Err(e) => {
                        eprintln!("Skipping chapter {}: Error: {}", chapter.number, e);
                        chapter_index += 1;
                        continue;
                    }
                }
            } else {
                break;
            }
        }

        if !page_ids_for_merged_doc.is_empty() {
            let merged_document = Document::with_version("1.5");
            let volume_path = finalize_and_save_volume(
                merged_document,
                documents_objects,
                documents_pages,
                page_ids_for_merged_doc,
                max_id,
                first_chapter_in_volume,
                last_chapter_number,
                output_dir,
            )?;

            volumes_created.push(volume_path);
            println!(
                " Contains chapters {} to {}. Total size: {:.2} MB",
                first_chapter_in_volume.number,
                last_chapter_number,
                (current_volume_size as f64) / 1024.0 / 1024.0
            );
        }
    }

    if volumes_created.is_empty() {
        eprintln!("\n Warning: No chapters were successfully merged.");
    }

    Ok(volumes_created)
}
