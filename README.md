<p align="center"><img src="assets/icon.png" width="124" alt="S en forma de rayo"></p>

# Suprime Text

[![Última versión de Suprime Text](https://img.shields.io/github/v/release/spcanales/suprime-text?label=versi%C3%B3n&color=41ecde&labelColor=172131&style=flat)](https://github.com/spcanales/suprime-text/releases/latest)

**by sp001** · Editor de texto y código escrito en Rust.

## Descargas

<p align="center">
  <a href="https://github.com/spcanales/suprime-text/releases/latest#:~:text=Descargas"><img src="assets/downloads/macos.svg" width="188" alt="Descargar para macOS · Apple Silicon e Intel"></a>
  <a href="https://github.com/spcanales/suprime-text/releases/latest#:~:text=Descargas"><img src="assets/downloads/windows.svg" width="188" alt="Descargar para Windows · x64"></a>
  <a href="https://github.com/spcanales/suprime-text/releases/latest#:~:text=Descargas"><img src="assets/downloads/linux.svg" width="188" alt="Descargar para Linux · x64 y ARM64"></a>
  <br>
  <sub>Los botones abren la última versión. Elige el paquete de tu sistema en <strong>Descargas</strong>.</sub>
</p>

## Historial de cambios

| Versión | Cambios principales |
| --- | --- |
| [v0.2.4](https://github.com/spcanales/suprime-text/releases/tag/v0.2.4) | Se corrigió la posición del cursor al final de las líneas largas. Ahora queda después del último carácter, incluso con el ajuste de línea activado. |
| [v0.2.3](https://github.com/spcanales/suprime-text/releases/tag/v0.2.3) | El menú de clic derecho permite cerrar una pestaña, las demás o las de la derecha y copiar la ruta del archivo. Los cierres en grupo respetan los cambios sin guardar. |
| [v0.2.2](https://github.com/spcanales/suprime-text/releases/tag/v0.2.2) | Se añadió el menú de clic derecho en el editor, con servicios de texto nativos en macOS y acciones básicas de edición en Windows, Linux y al usar varios cursores. |
| [v0.2.1](https://github.com/spcanales/suprime-text/releases/tag/v0.2.1) | El botón **+** junto a la última pestaña permite abrir un documento vacío con un clic. |
| [v0.2.0](https://github.com/spcanales/suprime-text/releases/tag/v0.2.0) | Primera versión publicada con el tema Suprime Night, paleta de comandos, búsqueda entre pestañas, edición con varios cursores y restauración de sesiones. |

## Capturas

### Cursor al final de la línea · v0.2.4

En líneas largas, el cursor podía quedar sobre la última letra aunque el texto se insertara en el lugar correcto. En la v0.2.4, el cursor queda justo después de la letra.

| Antes · v0.2.3 | Después · v0.2.4 |
| :---: | :---: |
| [![El cursor turquesa se superpone a la «o» final de «inmediato»](assets/screenshots/cursor-antes.png)](assets/screenshots/cursor-antes.png) | [![El cursor turquesa queda a la derecha de la «o» final de «inmediato»](assets/screenshots/cursor-despues.png)](assets/screenshots/cursor-despues.png) |

### Menú de pestañas · v0.2.3

Haz clic derecho sobre una pestaña o usa **Control + clic** en macOS. Las acciones se aplican a la pestaña señalada, aunque estés editando otra.

![Menú de la pestaña README.md con las opciones Cerrar pestaña, Cerrar las demás, Cerrar las de la derecha y Copiar ruta del archivo](assets/screenshots/menu-pestanas.png)

**Cerrar las demás** y **Cerrar las de la derecha** dejan abiertos los documentos con cambios sin guardar. Para descartar los cambios de una sola pestaña, elige **Cerrar pestaña** y repite la acción antes de que pasen cuatro segundos.

**Copiar ruta del archivo** copia la ruta completa sin cambiar de pestaña. Si la pestaña aún no tiene un archivo asociado, la opción aparece desactivada.

### Menú de texto · v0.2.2

**macOS** · Haz clic derecho o **Control + clic** sobre el texto seleccionado para abrir el menú nativo.

![Suprime Text v0.2.2 en macOS con el menú contextual sobre una selección en Rust y la opción Copiar resaltada](assets/screenshots/editor.png)

**Windows, Linux y selección múltiple** · El menú básico también aparece en macOS al trabajar con varios cursores.

![Menú básico de Suprime Text v0.2.2 con la opción Copy resaltada y dos apariciones de distance seleccionadas en Python](assets/screenshots/menu-basico.png)

### Paleta y búsqueda

| Paleta de comandos | Búsqueda en Python con el tema claro |
| :---: | :---: |
| [![Paleta de comandos con las acciones y sus atajos de teclado](assets/screenshots/paleta.png)](assets/screenshots/paleta.png) | [![Búsqueda de «star» con 17 coincidencias en catalog.py y el tema InspiredGitHub](assets/screenshots/busqueda.png)](assets/screenshots/busqueda.png) |

## Novedades

- **Menú contextual**. Haz clic derecho sobre una selección para cortarla o copiarla, o en otro punto para pegar ahí. En macOS también puedes usar **Control + clic** y acceder a las opciones de texto que ofrece el sistema. En Windows, Linux y con varios cursores, usa las flechas e Intro para elegir una acción o Esc para cerrar el menú.
- **Nueva pestaña**. Pulsa **+** junto a la última pestaña para abrir un documento vacío, igual que con `⌘N` o `Ctrl+N`.
- **Paleta de comandos** con búsqueda por letras en orden. Escribe `dupln` para encontrar `Duplicate Lines`.
- **Selector de pestañas** por nombre o carpeta, con prioridad para el nombre. Distingue archivos homónimos por ruta y número de pestaña.
- **Edición** con duplicado de bloques, limpieza de espacios finales y copia de la ruta del archivo. Cada transformación del texto se deshace en un paso.
- **Suprime Night** como tema inicial, accesos rápidos en documentos vacíos, indicador de pestaña activa y barra de estado con codificación y fin de línea.
- **Identidad independiente** con icono propio, ajustes, sesión y comunicación local separados de Oxide.

Se conservan los cursores múltiples, el resaltado de sintaxis en segundo plano, las búsquedas con expresiones regulares, los guardados atómicos y la restauración de sesiones.

## Uso

En macOS, abre **Suprime Text.app**. Puedes arrastrar archivos a la ventana o al icono del Dock. El menú **Suprime Text → About Suprime Text** muestra «by sp001». En cualquier plataforma también puedes buscar `About` en la paleta.

| macOS | Acción |
| --- | --- |
| ⌘⇧P | Abrir la paleta de comandos |
| ⌘P | Buscar entre las pestañas de esta ventana |
| ↑ / ↓ · Intro · Esc | Elegir, ejecutar o cancelar |
| ⌘⇧D | Duplicar las líneas seleccionadas o la línea actual |
| ⌘D | Seleccionar la siguiente coincidencia |
| ⌘⇧L | Dividir la selección en líneas |
| ⌘F · ⌘⌥F | Buscar · buscar y reemplazar |
| ⌃G | Ir a una línea o a línea y columna, por ejemplo `25:8` |
| ⌥Z | Alternar ajuste de línea |
| ⌘N · ⌘O · ⌘S · ⌘⇧S | Crear pestaña · abrir · guardar · guardar como |
| ⌘, | Editar ajustes |
| ⌘Q | Salir y conservar la sesión |

En Windows y Linux sustituye ⌘ por Ctrl. Usa Ctrl+H para reemplazar. La paleta permite ejecutar `Trim Trailing Whitespace` en todo el archivo y `Copy File Path` para copiar su ruta.

## Compilar

Requiere Rust 1.88 o superior y Cargo. En macOS usa las herramientas de línea de comandos de Xcode.

```sh
cargo test --release --locked
cargo build --release --locked
./target/release/suprime-text notas.md src/main.rs
./target/release/suprime-text --wait notas.md
./target/release/suprime-text --about
```

Para crear el paquete de macOS con firma local en la arquitectura del equipo, ejecuta lo siguiente.

```sh
./scripts/bundle-macos.sh
open "target/release/Suprime Text.app"
```

El script no instala la aplicación. La firma es ad hoc, sin notarización. Los recursos ICNS, ICO y PNG ya están incluidos. Para regenerarlos en macOS a partir de [icon.png](assets/icon.png), usa ImageMagick e `./scripts/icons.sh`. El [prompt del icono](assets/icon-prompt.txt) corresponde a ImageGen.

## Configuración

Los ajustes se guardan en `~/.config/suprime-text/settings.toml` o `%APPDATA%\\suprime-text\\settings.toml`. Guardar ese archivo desde el editor aplica los cambios. El tema se puede cambiar a `InspiredGitHub` para un fondo claro. Las gramáticas adicionales van en `syntaxes/` y los temas en `themes/` dentro de la carpeta de configuración.

```toml
theme = "Suprime Night"
font_size = 14
tab_size = 4
word_wrap = false
format_on_save = false

[[formatter]]
extensions = ["rs"]
command = ["rustfmt", "--edition", "2021", "--emit", "stdout"]
```

El formateador se ejecuta con ⇧⌥F. La sesión local guarda también los cambios sin guardar en texto plano. En macOS se ubica en `~/Library/Application Support/suprime-text/session.json`. La variable `SUPRIME_DATA_DIR` permite cambiar la ubicación de los datos.

## Créditos y licencia

Suprime Text es una adaptación de [Oxide](https://github.com/edkranz/oxide) de Eddie Kranz, basada en la [revisión ecb7088](https://github.com/edkranz/oxide/tree/ecb70887ff22bc129d5febf31c03d1dbf996083a). El código original se distribuye bajo la [licencia MIT](LICENSE). **Copyright (c) 2026 Eddie Kranz**. El archivo LICENSE conserva íntegros el aviso, los permisos y la exención de responsabilidad. La aplicación para macOS también incluye una copia en Contents/Resources.
