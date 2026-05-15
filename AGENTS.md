# Excede - Desbloqueador de Excel y Gestor ZIP

Aplicación híbrida CLI + GUI (Tauri) en Rust para desbloquear hojas de archivos Excel (.xlsx) y gestionar archivos ZIP.

## Estado actual

- Binario dual: sin argumentos abre GUI, con argumentos ejecuta CLI
- GUI con Tauri v2 funcionando en Linux Mint 22.3
- Desbloqueo de protección de hojas Excel (.xlsx)
- Gestión completa de archivos ZIP

## Desarrollo

```bash
# Compilar
cargo build --release

# Ejecutar GUI (sin argumentos)
./target/release/excede

# Ejecutar CLI
./target/release/excede <comando>
```

## Comandos CLI disponibles

### Desbloquear Excel
```bash
# Quitar protección de hojas de un archivo Excel
excede unlock archivo.xlsx
# Genera: unlock.archivo.xlsx en el mismo directorio
```

### Gestión ZIP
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

## Estructura del proyecto

```
excede/
├── src/
│   ├── main.rs          # Entry point dual (CLI/GUI)
│   ├── commands.rs      # Comandos Tauri + ZIP
│   ├── excel.rs         # Lógica de desbloqueo Excel
│   └── lib.rs           # (legacy, no usado)
├── dist/
│   ├── index.html       # Frontend HTML
│   ├── styles.css       # Estilos CSS
│   └── app.js           # Lógica JavaScript
├── icons/               # Iconos de la app
├── Cargo.toml
├── tauri.conf.json
├── build.rs
└── .editorconfig
```

## Cómo funciona el desbloqueo

Un archivo `.xlsx` es un ZIP con XMLs internos. La protección de hojas se almacena como elemento `<sheetProtection>` en `xl/worksheets/sheet*.xml`. El proceso:

1. Abre el archivo como ZIP
2. Para cada `sheet*.xml`: parsea XML y elimina `<sheetProtection>`
3. Reempaqueta todo en un nuevo archivo `unlock.{nombre}.xlsx`
4. El archivo original permanece intacto

> Para el libro funciona igual, se quita el nodo `<workbookProtection>`

## Dependencias

- `zip` - manejo de archivos ZIP
- `quick-xml` - parsing/modificación XML
- `clap` - CLI argument parsing
- `log` / `env_logger` - logging
- `serde` / `serde_json` - serialización
- `tauri` v2 - framework GUI
- `tauri-plugin-shell`, `dialog`, `fs`, `single-instance`
- `rfd` - diálogos nativos de selección de archivos

## Prerrequisitos del sistema (Linux)

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget \
  file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```
