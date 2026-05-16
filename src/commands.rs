use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

#[derive(Debug, Serialize, Deserialize)]
pub struct ZipEntry {
    pub name: String,
    pub size: u64,
    pub compressed: u64,
    pub is_dir: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZipInfo {
    pub entries: Vec<ZipEntry>,
    pub file_count: usize,
    pub dir_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DialogOptions {
    pub multiple: Option<bool>,
    pub directory: Option<bool>,
    pub filters: Option<Vec<DialogFilter>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

#[tauri::command]
pub fn select_file(options: DialogOptions) -> Result<Option<String>, String> {
    let mut dialog = rfd::FileDialog::new();
    
    if let Some(filters) = &options.filters {
        for filter in filters {
            let exts: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
            dialog = dialog.add_filter(&filter.name, &exts);
        }
    }
    
    if options.directory.unwrap_or(false) {
        match dialog.pick_folder() {
            Some(path) => Ok(path.to_str().map(|s| s.to_string())),
            None => Ok(None),
        }
    } else if options.multiple.unwrap_or(false) {
        match dialog.pick_files() {
            Some(paths) => {
                let paths: Vec<String> = paths.iter().filter_map(|p| p.to_str()).map(|s| s.to_string()).collect();
                Ok(Some(serde_json::to_string(&paths).map_err(|e| e.to_string())?))
            }
            None => Ok(None),
        }
    } else {
        match dialog.pick_file() {
            Some(path) => Ok(path.to_str().map(|s| s.to_string())),
            None => Ok(None),
        }
    }
}

#[tauri::command]
pub fn save_file(options: DialogOptions) -> Result<Option<String>, String> {
    let mut dialog = rfd::FileDialog::new();
    
    if let Some(filters) = &options.filters {
        for filter in filters {
            let exts: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
            dialog = dialog.add_filter(&filter.name, &exts);
        }
    }
    
    match dialog.save_file() {
        Some(path) => Ok(path.to_str().map(|s| s.to_string())),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn list_zip(path: &str) -> Result<ZipInfo, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;

    let mut entries = Vec::new();
    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(|e| e.to_string())?;
        entries.push(ZipEntry {
            name: file.name().to_string(),
            size: file.size(),
            compressed: file.compressed_size(),
            is_dir: file.is_dir(),
        });
    }

    let file_count = entries.iter().filter(|e| !e.is_dir).count();
    let dir_count = entries.iter().filter(|e| e.is_dir).count();

    Ok(ZipInfo { entries, file_count, dir_count })
}

#[tauri::command]
pub fn extract_zip(path: &str, destination: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;

    let dest = PathBuf::from(destination);
    archive.extract(&dest).map_err(|e| e.to_string())?;

    Ok(format!("Archivos extraídos a: {}", destination))
}

#[tauri::command]
pub fn read_file(path: &str, entry: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;

    let mut file = archive.by_name(entry).map_err(|e| e.to_string())?;
    let mut content = String::new();
    file.read_to_string(&mut content).map_err(|e| e.to_string())?;

    Ok(content)
}

#[tauri::command]
pub fn create_zip(output: &str, files: Vec<String>) -> Result<String, String> {
    let file = File::create(output).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);

    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    for file_path in &files {
        let path = PathBuf::from(file_path);
        if let Some(name) = path.file_name() {
            let name_str = name.to_string_lossy().to_string();

            if path.is_dir() {
                let dir_name = format!("{}/", name_str);
                zip.add_directory(&dir_name, options).map_err(|e| e.to_string())?;
            } else if path.exists() {
                let mut f = File::open(&path).map_err(|e| e.to_string())?;
                let mut buffer = Vec::new();
                f.read_to_end(&mut buffer).map_err(|e| e.to_string())?;

                zip.start_file(&name_str, options).map_err(|e| e.to_string())?;
                zip.write_all(&buffer).map_err(|e| e.to_string())?;
            }
        }
    }

    zip.finish().map_err(|e| e.to_string())?;
    Ok(format!("ZIP creado: {}", output))
}

#[tauri::command]
pub fn replace_file(path: &str, entry: &str, content: &str) -> Result<String, String> {
    let temp_path = format!("{}.tmp", path);

    let input_file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(input_file).map_err(|e| e.to_string())?;

    let output_file = File::create(&temp_path).map_err(|e| e.to_string())?;
    let mut zip_writer = ZipWriter::new(output_file);

    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_string();

        if name == entry {
            zip_writer.start_file(&name, options).map_err(|e| e.to_string())?;
            zip_writer.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
        } else {
            let mut buffer = Vec::new();
            file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;

            if file.is_dir() {
                zip_writer.add_directory(&name, options).map_err(|e| e.to_string())?;
            } else {
                zip_writer.start_file(&name, options).map_err(|e| e.to_string())?;
                zip_writer.write_all(&buffer).map_err(|e| e.to_string())?;
            }
        }
    }

    zip_writer.finish().map_err(|e| e.to_string())?;
    std::fs::rename(&temp_path, path).map_err(|e| e.to_string())?;

    Ok(format!("Archivo {} reemplazado en {}", entry, path))
}

#[tauri::command]
pub fn unlock_excel(path: &str, password: Option<String>) -> Result<String, String> {
    let output_path = crate::excel::generate_unlock_path(path);
    crate::excel::unlock_excel(path, &output_path, password.as_deref())
}
