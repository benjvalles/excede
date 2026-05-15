# excede

> Desprotege todas las hojas de un archivo `.xlsx` al instante — sin contraseñas, sin Excel, sin complicaciones.

[![Licencia: Apache-2.0](https://img.shields.io/badge/licencia-Apache--2.0-blue.svg)](LICENSE-APACHE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org)

---

## ¿Qué hace?

`excede` elimina la protección de **todas las hojas** de un archivo Excel (`.xlsx`) de forma automática. No importa cuántas hojas tenga el archivo: las desprotege todas de una sola vez.

Útil cuando:
- Olvidaste la contraseña de protección de una hoja
- Recibes archivos bloqueados y necesitas editarlos
- Automatizas flujos de trabajo con hojas de Excel

---

## Instalación

### Desde código fuente

Necesitas tener [Rust instalado](https://rustup.rs/).

```bash
git clone https://github.com/benjvalles/excede.git
cd excede
cargo build --release
```

El binario quedará en `target/release/excede`.

### Desde cargo (próximamente)

```bash
cargo install excede
```

---

## Uso

```bash
excede archivo.xlsx
```

Esto genera un nuevo archivo `archivo_unlocked.xlsx` en el mismo directorio, con todas las hojas desprotegidas. El archivo original **no se modifica**.

### Opciones

```
USAGE:
    excede [OPTIONS] <ARCHIVO>

ARGS:
    <ARCHIVO>    Ruta al archivo .xlsx

OPTIONS:
    -o, --output <SALIDA>    Ruta del archivo de salida [por defecto: <nombre>_unlocked.xlsx]
    -h, --help               Muestra esta ayuda
    -V, --version            Muestra la versión
```

---

## Cómo funciona

Un archivo `.xlsx` es internamente un `.zip` con archivos XML. La protección de cada hoja se almacena en una etiqueta `<sheetProtection>` dentro del XML correspondiente. `excede` desempaqueta el archivo, elimina esas etiquetas y vuelve a empaquetarlo — todo en memoria, sin escribir archivos temporales en disco.

---

## Contribuir

¡Las contribuciones son bienvenidas! Este proyecto sigue un modelo de **mantenedor único**: cualquiera puede proponer cambios mediante un Pull Request, y el mantenedor decide si se integran al proyecto oficial.

### Pasos para contribuir

1. Haz un fork del repositorio
2. Crea una rama para tu cambio: `git checkout -b mi-mejora`
3. Realiza tus cambios y añade tests si corresponde
4. Abre un Pull Request describiendo qué cambia y por qué

Por favor, revisa las [issues abiertas](../../issues) antes de empezar a trabajar en algo nuevo, para evitar trabajo duplicado.

---

## Licencia

Distribuido bajo licencia **Apache 2.0**.

Consulta el archivo [`LICENSE-APACHE`](LICENSE-APACHE) para más detalles.

---

## Autor

Mantenido por [@benjvalles](https://github.com/benjvalles).
