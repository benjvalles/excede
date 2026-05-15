#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod excel;
mod encryption;

use log::LevelFilter;
use tauri::Manager;

fn run_gui() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = app.get_webview_window("main").unwrap().set_focus();
        }))
        .invoke_handler(tauri::generate_handler![
            commands::list_zip,
            commands::extract_zip,
            commands::read_file,
            commands::create_zip,
            commands::replace_file,
            commands::select_file,
            commands::save_file,
            commands::unlock_excel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn run_cli() {
    use clap::{Parser, Subcommand};
    use std::fs::File;
    use std::io::{Read, Write};
    use std::path::PathBuf;
    use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
    use log::info;

    #[derive(Parser)]
    #[command(name = "excede")]
    #[command(about = "Desbloqueador de Excel y gestor ZIP", long_about = None)]
    struct Cli {
        #[command(subcommand)]
        command: Commands,
    }

    #[derive(Subcommand)]
    enum Commands {
        List {
            #[arg(help = "Ruta del archivo ZIP")]
            path: String,
        },
        Extract {
            #[arg(help = "Ruta del archivo ZIP")]
            path: String,
            #[arg(help = "Carpeta de destino")]
            destination: String,
        },
        Read {
            #[arg(help = "Ruta del archivo ZIP")]
            path: String,
            #[arg(help = "Nombre del archivo dentro del ZIP")]
            entry: String,
        },
        Create {
            #[arg(help = "Ruta del archivo ZIP de salida")]
            output: String,
            #[arg(help = "Archivos a comprimir (separados por espacio)")]
            files: Vec<String>,
        },
        Replace {
            #[arg(help = "Ruta del archivo ZIP")]
            path: String,
            #[arg(help = "Nombre del archivo a reemplazar")]
            entry: String,
            #[arg(help = "Nuevo contenido (desde stdin)")]
            content: Option<String>,
        },
        Unlock {
            #[arg(help = "Ruta del archivo Excel (.xlsx)")]
            path: String,
            #[arg(short, long, help = "Contraseña si el archivo está cifrado")]
            password: Option<String>,
        },
    }

    fn list_zip(path: &str) {
        info!("Listando contenido de: {}", path);
        let file = File::open(path).expect("No se pudo abrir el archivo");
        let mut archive = ZipArchive::new(file).expect("No es un archivo ZIP válido");

        println!("\nContenido de {}:\n", path);
        println!("{:<40} {:>10} {:>10}", "Nombre", "Tamaño", "Comprimido");
        println!("{}", "-".repeat(60));

        for i in 0..archive.len() {
            let file = archive.by_index(i).unwrap();
            let name = file.name();
            let size = file.size();
            let compressed = file.compressed_size();

            if file.is_dir() {
                println!("{:<40} {:>10} {:>10}", format!("{}/", name), "-", "-");
            } else {
                println!("{:<40} {:>10} {:>10}", name, format_size(size), format_size(compressed));
            }
        }

        let file_count = (0..archive.len()).filter(|i| !archive.by_index(*i).unwrap().is_dir()).count();
        let dir_count = (0..archive.len()).filter(|i| archive.by_index(*i).unwrap().is_dir()).count();
        println!("\nTotal: {} archivos, {} directorios", file_count, dir_count);
    }

    fn extract_zip(path: &str, destination: &str) {
        info!("Extrayendo {} a {}", path, destination);
        let file = File::open(path).expect("No se pudo abrir el archivo");
        let mut archive = ZipArchive::new(file).expect("No es un archivo ZIP válido");
        let dest = PathBuf::from(destination);
        archive.extract(&dest).expect("Error al extraer");
        println!("Archivos extraídos a: {}", destination);
    }

    fn read_file(path: &str, entry: &str) {
        info!("Leyendo {} de {}", entry, path);
        let file = File::open(path).expect("No se pudo abrir el archivo");
        let mut archive = ZipArchive::new(file).expect("No es un archivo ZIP válido");
        let mut file = archive.by_name(entry).expect("Archivo no encontrado");
        let mut content = String::new();
        file.read_to_string(&mut content).expect("Error al leer contenido");
        println!("{}", content);
    }

    fn create_zip(output: &str, files: &[String]) {
        info!("Creando {} con {} archivos", output, files.len());
        let file = File::create(output).expect("No se pudo crear el archivo");
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(6));

        for file_path in files {
            let path = PathBuf::from(file_path);
            if let Some(name) = path.file_name() {
                let name_str = name.to_string_lossy().to_string();
                if path.is_dir() {
                    let dir_name = format!("{}/", name_str);
                    zip.add_directory(&dir_name, options).expect("Error al agregar directorio");
                } else {
                    let mut f = File::open(&path).expect("No se pudo abrir el archivo");
                    let mut buffer = Vec::new();
                    f.read_to_end(&mut buffer).expect("Error al leer archivo");
                    zip.start_file(&name_str, options).expect("Error al agregar archivo");
                    zip.write_all(&buffer).expect("Error al escribir en el ZIP");
                }
            }
        }
        zip.finish().expect("Error al finalizar el ZIP");
        println!("ZIP creado: {}", output);
    }

    fn replace_file(path: &str, entry: &str, content: Option<&str>) {
        let new_content = match content {
            Some(c) => c.to_string(),
            None => {
                println!("Ingresa el nuevo contenido (Ctrl+D para terminar):");
                std::io::read_to_string(&mut std::io::stdin()).unwrap_or_default()
            }
        };
        info!("Reemplazando {} en {}", entry, path);
        let temp_path = format!("{}.tmp", path);
        let input_file = File::open(path).expect("No se pudo abrir el archivo");
        let mut archive = ZipArchive::new(input_file).expect("No es un archivo ZIP válido");
        let output_file = File::create(&temp_path).expect("No se pudo crear archivo temporal");
        let mut zip_writer = ZipWriter::new(output_file);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(6));

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).unwrap();
            let name = file.name().to_string();
            if name == entry {
                zip_writer.start_file(&name, options).expect("Error al escribir archivo");
                zip_writer.write_all(new_content.as_bytes()).expect("Error al escribir contenido");
            } else {
                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer).expect("Error al leer archivo");
                if file.is_dir() {
                    zip_writer.add_directory(&name, options).expect("Error al agregar directorio");
                } else {
                    zip_writer.start_file(&name, options).expect("Error al agregar archivo");
                    zip_writer.write_all(&buffer).expect("Error al escribir buffer");
                }
            }
        }
        zip_writer.finish().expect("Error al finalizar ZIP");
        std::fs::rename(&temp_path, path).expect("Error al renombrar");
        println!("Archivo {} reemplazado en {}", entry, path);
    }

    fn format_size(bytes: u64) -> String {
        if bytes == 0 { return "0 B".to_string(); }
        let k = 1024.0;
        let sizes = ["B", "KB", "MB", "GB"];
        let i = (bytes as f64).log(k).floor() as i32;
        format!("{:.1} {}", bytes as f64 / k.powi(i), sizes[i as usize])
    }

    let cli = Cli::parse();
    match cli.command {
        Commands::List { path } => list_zip(&path),
        Commands::Extract { path, destination } => extract_zip(&path, &destination),
        Commands::Read { path, entry } => read_file(&path, &entry),
        Commands::Create { output, files } => create_zip(&output, &files),
        Commands::Replace { path, entry, content } => replace_file(&path, &entry, content.as_deref()),
        Commands::Unlock { path, password } => {
            let output_path = excel::generate_unlock_path(&path);
            match excel::unlock_excel(&path, &output_path, password.as_deref()) {
                Ok(msg) => println!("{}", msg),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    }
}

fn main() {
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        run_gui();
    } else {
        run_cli();
    }
}
