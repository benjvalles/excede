# Excede - Gestor de ZIP

Aplicación en Rust para comprimir, descomprimir y modificar archivos ZIP.

## Estado actual

- CLI funcional en `/mnt/c/dev/xlsde/excede/`
- Binario compilado en `target/release/excede`
- Tauri no disponible en este entorno (falta GTK en Linux)

## Desarrollo

```bash
cd /mnt/c/dev/xlsde/excede

# Compilar
cargo build --release

# Ejecutar
cargo run --release -- <comando>
```

## Comandos disponibles

```bash
# Listar contenido de un ZIP
excede list archivo.zip

# Extraer ZIP
excede extract archivo.zip destino/

# Leer archivo dentro del ZIP
excede read archivo.zip nombre_archivo

# Crear ZIP
excede create salida.zip archivo1.txt archivo2.txt

# Reemplazar archivo en ZIP (contenido desde stdin)
excede replace archivo.zip nombre_archivo
```

## Para convertir a Tauri (Windows)

1. Añadir dependencias Tauri al Cargo.toml:
```toml
tauri = { version = "2", features = ["devtools"] }
tauri-plugin-shell = "2"
tauri-plugin-dialog = "2"
```

2. Crear estructura `src-tauri/` con:
   - `tauri.conf.json`
   - `build.rs`
   - `src/main.rs` con comandos Tauri

3. Añadir frontend HTML en `dist/`

4. Compilar con: `cargo tauri build`

## Dependencias

- `zip` - manejo de archivos ZIP
- `clap` - CLI argument parsing
- `log` / `env_logger` - logging
- `serde` - serialización (preparado para Tauri)