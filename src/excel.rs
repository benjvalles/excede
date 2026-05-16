use std::fs::File;
use std::io::{Read, Write, Cursor};
use std::path::Path;
use zip::{ZipArchive, ZipWriter};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use quick_xml::writer::Writer as XmlWriter;
use log::info;

pub fn unlock_excel(input_path: &str, output_path: &str, password: Option<&str>) -> Result<String, String> {
    info!("Desbloqueando: {}", input_path);

    let input_file = File::open(input_path)
        .map_err(|e| format!("No se pudo abrir el archivo: {}", e))?;

    let mut archive = ZipArchive::new(input_file)
        .map_err(|e| format!("No es un archivo .xlsx válido: {}", e))?;

    let decrypted_content = if crate::encryption::is_encrypted(&mut archive) {
        info!("Archivo cifrado detectado");
        let pwd = password.ok_or("El archivo está cifrado. Se requiere contraseña")?;
        crate::encryption::decrypt_file(&mut archive, pwd)?
    } else {
        info!("Archivo no cifrado");
        Vec::new()
    };

    let output_file = File::create(output_path)
        .map_err(|e| format!("No se pudo crear el archivo de salida: {}", e))?;

    let mut zip_writer = ZipWriter::new(output_file);

    let mut sheets_unlocked = 0;
    let mut workbook_unlocked = false;

    if !decrypted_content.is_empty() {
        let decrypted_archive = ZipArchive::new(Cursor::new(decrypted_content))
            .map_err(|e| format!("Error al abrir archivo descifrado: {}", e))?;

        process_archive(decrypted_archive, &mut zip_writer, &mut sheets_unlocked, &mut workbook_unlocked)?;
    } else {
        process_archive(archive, &mut zip_writer, &mut sheets_unlocked, &mut workbook_unlocked)?;
    }

    zip_writer.finish()
        .map_err(|e| format!("Error al finalizar ZIP: {}", e))?;

    let mut msg = format!("Archivo desbloqueado guardado en: {}", output_path);
    if sheets_unlocked > 0 {
        msg.push_str(&format!("\nHojas desbloqueadas: {}", sheets_unlocked));
    }
    if workbook_unlocked {
        msg.push_str("\nProtección del libro eliminada");
    }
    if sheets_unlocked == 0 && !workbook_unlocked {
        msg.push_str("\nNo se encontró protección que eliminar");
    }

    Ok(msg)
}

fn process_archive<R: Read + std::io::Seek>(
    mut archive: ZipArchive<R>,
    zip_writer: &mut ZipWriter<File>,
    sheets_unlocked: &mut usize,
    workbook_unlocked: &mut bool,
) -> Result<(), String> {
    for i in 0..archive.len() {
        let entry = archive.by_index(i)
            .map_err(|e| format!("Error al leer entrada del ZIP: {}", e))?;

        let name = entry.name().to_string();

        if name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
            let mut content = Vec::new();
            drop(entry);
            let mut entry = archive.by_index(i)
                .map_err(|e| format!("Error al leer entrada del ZIP: {}", e))?;
            entry.read_to_end(&mut content)
                .map_err(|e| format!("Error al leer contenido: {}", e))?;

            let modified = remove_xml_element(&content, b"sheetProtection")?;
            if modified != content {
                *sheets_unlocked += 1;
            }

            write_to_zip(zip_writer, &name, &modified)?;
        } else if name == "xl/workbook.xml" {
            let mut content = Vec::new();
            drop(entry);
            let mut entry = archive.by_index(i)
                .map_err(|e| format!("Error al leer entrada del ZIP: {}", e))?;
            entry.read_to_end(&mut content)
                .map_err(|e| format!("Error al leer contenido: {}", e))?;

            let modified = remove_xml_element(&content, b"workbookProtection")?;
            if modified != content {
                *workbook_unlocked = true;
            }

            write_to_zip(zip_writer, &name, &modified)?;
        } else if name == "EncryptionInfo" || name == "EncryptedPackage" {
            continue;
        } else {
            let mut content = Vec::new();
            drop(entry);
            let mut entry = archive.by_index(i)
                .map_err(|e| format!("Error al leer entrada del ZIP: {}", e))?;
            entry.read_to_end(&mut content)
                .map_err(|e| format!("Error al leer contenido: {}", e))?;

            write_to_zip(zip_writer, &name, &content)?;
        }
    }

    Ok(())
}

fn remove_xml_element(xml_content: &[u8], element_name: &[u8]) -> Result<Vec<u8>, String> {
    let xml_str = String::from_utf8_lossy(xml_content);
    let mut reader = Reader::from_str(&xml_str);

    let mut writer = XmlWriter::new(Cursor::new(Vec::new()));
    let mut skip_depth = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                if e.name().as_ref() == element_name {
                    skip_depth += 1;
                    continue;
                }
                if skip_depth == 0 {
                    writer.write_event(Event::Start(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::Empty(ref e)) => {
                if e.name().as_ref() != element_name {
                    if skip_depth == 0 {
                        writer.write_event(Event::Empty(e.to_owned()))
                            .map_err(|e| format!("Error al escribir XML: {}", e))?;
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == element_name {
                    skip_depth -= 1;
                    continue;
                }
                if skip_depth == 0 {
                    writer.write_event(Event::End(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::Text(ref e)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::Text(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::Comment(ref e)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::Comment(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::CData(ref e)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::CData(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::Decl(ref e)) => {
                writer.write_event(Event::Decl(e.to_owned()))
                    .map_err(|e| format!("Error al escribir XML: {}", e))?;
            }
            Ok(Event::PI(ref e)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::PI(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::DocType(ref e)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::DocType(e.to_owned()))
                        .map_err(|e| format!("Error al escribir XML: {}", e))?;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("Error al parsear XML: {}", e)),
        }
    }

    let result = writer.into_inner().into_inner();
    Ok(result)
}

fn write_to_zip(
    zip_writer: &mut ZipWriter<File>,
    name: &str,
    content: &[u8],
) -> Result<(), String> {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    zip_writer.start_file(name, options)
        .map_err(|e| format!("Error al escribir en ZIP: {}", e))?;
    zip_writer.write_all(content)
        .map_err(|e| format!("Error al escribir contenido: {}", e))?;

    Ok(())
}

pub fn generate_unlock_path(input_path: &str) -> String {
    let path = Path::new(input_path);
    let parent = path.parent().unwrap_or(Path::new(""));
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("xlsx");

    parent.join(format!("unlock.{}.{}", stem, extension))
        .to_string_lossy()
        .to_string()
}
