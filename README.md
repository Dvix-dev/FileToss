<p align="center">
  <img src="assets/icon.png" width="132" alt="Icono de FileToss: papelera negra con una flecha roja hacia la izquierda">
</p>

<h1 align="center">FileToss</h1>

<p align="center">
  <strong>Encuentra lo que llena tu PC. Tira lo que sobra.</strong><br>
  Decide qué se queda y qué va a la Papelera: <strong>izquierda para tirar, derecha para conservar.</strong>
</p>

<p align="center">
  <a href="#inicio-rápido-para-todos"><img src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-15130f?style=for-the-badge&logo=windows11&logoColor=ece6da" alt="Windows, Linux y macOS"></a>
  <a href="#cómo-funciona-por-dentro"><img src="https://img.shields.io/badge/Rust-nativo-d63a1a?style=for-the-badge&logo=rust&logoColor=ffffff" alt="Rust nativo"></a>
  <a href="#cómo-funciona-por-dentro"><img src="https://img.shields.io/badge/Tamaño-1.73%20MB-2c6a3a?style=for-the-badge" alt="Ejecutable de 1.73 MB"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-15130f?style=for-the-badge" alt="Licencia MIT"></a>
</p>

<p align="center">
  <em>Gratis y sin límites. Sin instalación ni conexión a internet.</em>
</p>

---

## ¿Qué es FileToss?

FileToss es un limpiador de disco para **Windows, Linux y macOS** con una idea muy simple: **pesar primero, borrar después**.

En lugar de buscar archivos gigantes dentro de carpetas interminables, FileToss analiza una carpeta o una unidad completa, ordena el contenido de mayor a menor tamaño y te lo muestra como un mazo de tarjetas. Revisas una tarjeta, miras la vista previa y decides con una tecla:

| Decisión | Tecla | Qué ocurre |
| --- | --- | --- |
| **Tirar** | `←` o `A` | El archivo o la carpeta va a la **Papelera** del sistema. |
| **Conservar** | `→` o `D` | El elemento se queda donde está. |
| **Deshacer** | `Z` | Recupera tu última decisión durante los 4 segundos de margen. |

Nada se borra de forma permanente en el PC: todo entra primero en la Papelera del sistema (Papelera de reciclaje en Windows, Papelera en macOS y Papelera de escritorio en Linux). Puedes recuperarlo hasta que vacíes la Papelera.

En Windows, FileToss también puede conectarse a un **teléfono Android por USB** (MTP) para ver qué ocupa espacio y borrar contenido desde la misma interfaz. En el teléfono, borrar sí es permanente.

> **Privacidad primero:** la aplicación corre solo en `127.0.0.1` (tu propia PC), no envía datos a ningún servidor y no necesita internet. Las fuentes y la interfaz vienen dentro del ejecutable.

---

## 🚀 Inicio rápido para todos

Esta guía es para cualquier persona, aunque nunca haya usado una herramienta así. No hace falta instalar nada más.

### 1. Abre FileToss

Descarga el archivo de la [última release](https://github.com/Dvix-dev/FileToss/releases/latest) según tu sistema:

| Sistema | Archivo |
| --- | --- |
| Windows 10/11 (x64) | `FileToss.exe` |
| Linux (x64) | `FileToss-linux-x86_64` |
| macOS Apple Silicon | `FileToss-macos-arm64` |
| macOS Intel | `FileToss-macos-x86_64` |

En Windows, haz doble clic en **`FileToss.exe`**. En Linux y macOS, dale permiso de ejecución y ábrelo desde una terminal:

```sh
chmod +x FileToss-linux-x86_64
./FileToss-linux-x86_64
```

En macOS usa `FileToss-macos-arm64` o `FileToss-macos-x86_64` en lugar de `FileToss-linux-x86_64`. Si Gatekeeper bloquea el archivo descargado, ejecuta `xattr -d com.apple.quarantine FileToss-macos-arm64` (con el nombre de tu archivo) o ábrelo desde **Ajustes del Sistema → Privacidad y seguridad**.

Se abrirá una ventana de consola y, un segundo después, tu navegador abrirá **`http://127.0.0.1:8765`**. **Deja la ventana abierta mientras uses la aplicación.** Si la cierras (o pulsas `Ctrl+C`), FileToss se apaga.

También puedes ejecutar la versión de desarrollo de la carpeta **`dist`** en Windows.

> **¿Windows muestra un aviso de seguridad?** Es normal en programas sin firma comercial. Pulsa **Más información** y después **Ejecutar de todas formas**. El programa no necesita administrador para funcionar.

> **¿Ya había otro FileToss abierto?** FileToss no muestra un error: detecta el que ya está en marcha y abre la interfaz existente en el navegador.

> **Idioma:** cambia entre inglés y español con los botones **EN | ES** de la barra superior. La primera vez FileToss elige español si tu navegador está en español y después recuerda tu elección.

### 2. Elige qué quieres revisar

Verás la pantalla de inicio con varias opciones:

- **Sospechosos habituales** (`Usual suspects`): accesos directos a **Descargas**, **Escritorio**, **Vídeos**, **Documentos**, **Imágenes**, **Música**, **AppData Local**, la carpeta personal y **Temp**. Es la forma más rápida de empezar.
- **Unidades completas** (`Whole drives`): analiza todo un disco, por ejemplo `C:\`. Tarda más porque revisa más archivos.
- También puedes escribir una ruta concreta en el cuadro de texto y pulsar **Pésalo** (`Weigh it`) (por ejemplo `C:\Users\tu-nombre\Downloads`).
- Si conectas un Android por USB, aparecerá una sección con el teléfono.

Pulsa una opción y espera. Verás una pantalla de escaneo con el número de archivos, los gigas revisados y la carpeta actual. Puedes cancelar con el botón **Cancelar** o la tecla `Esc`.

### 3. Revisa los resultados

Al terminar el escaneo verás dos zonas:

- **A la izquierda:** la lista de lo que más pesa en esa ubicación. Puedes cambiar entre **En esta carpeta** (`In this folder`) y **Archivos más grandes** (`Biggest files inside`).
- **A la derecha:** la tarjeta del elemento actual, con vista previa si es una imagen, video, audio, PDF, texto o ZIP.

Para cada tarjeta:

1. Mira el nombre, el tamaño y la vista previa.
2. Pulsa **`←`** (o el botón **Tirar**) para enviarlo a la Papelera.
3. Pulsa **`→`** (o el botón **Conservar**) para conservarlo.
4. Usa **`↑`** y **`↓`** para moverte entre tarjetas.
5. Si te arrepientes de una decisión, pulsa **`Z`** antes de que pasen 4 segundos.

**Consejos útiles:**

- Pulsa **`Enter`** sobre una carpeta, o el botón **Abrir carpeta para limpiar** de la tarjeta, para entrar en ella y limpiar su contenido dentro de FileToss sin salir a otra ventana.
- Pulsa **`Backspace`** o el botón **Subir un nivel** de la ruta para volver a la carpeta anterior.
- Pulsa **`Tab`** para alternar entre la lista de la carpeta y los archivos más grandes.
- Pulsa **`Espacio`** para reproducir o pausar un video o audio, o para ver una vista previa.
- Pulsa **`E`** para mostrar el archivo en el Explorador de Windows.
- Pulsa **`O`** para abrirlo con su aplicación normal.

### 4. Libera el espacio de verdad

Cuando envías algo a la Papelera, el archivo **sigue ocupando espacio en el disco** hasta que vacías la Papelera. El botón **Vaciar papelera** de la parte superior abre el aviso nativo de Windows; en Linux y macOS vacía la Papelera del sistema directamente. Hazlo solo cuando estés seguro de que no necesitas recuperar nada.

En la parte superior también ves:

- El **estado y tamaño de la Papelera**.
- El espacio libre de cada **unidad**.

FileToss es **gratis y sin límites**: puedes tirar todo lo que quieras, sin cuenta ni licencia.

### 5. Si conectas un teléfono Android

El soporte de teléfonos por USB solo está disponible en Windows.

1. Conecta el teléfono por USB y desbloquéalo.
2. En el teléfono, acepta el permiso de **transferencia de archivos** (MTP).
3. El teléfono aparecerá en la pantalla de inicio de FileToss.
4. Pulsa el teléfono para analizarlo. Verás las carpetas y archivos que más ocupan.
5. En el teléfono, **Tirar borra de forma permanente** (no va a la Papelera de Windows). Pulsa **Cancelar** durante la cuenta atrás si quieres arrepentirte.

### 6. Cerrar FileToss

Cierra la ventana negra de consola o pulsa `Ctrl+C` en ella. También puedes cerrar la pestaña del navegador; el programa se queda abierto hasta que cierres la consola.

---

## ✨ Qué puedes hacer con FileToss

- **Escaneo rápido y paralelo** de carpetas, unidades completas y teléfonos.
- **Buscador de archivos duplicados**: analiza una carpeta, agrupa los archivos idénticos por contenido (tamaño y SHA-256) y muestra cuánto espacio puedes liberar. Marcas las copias sobrantes y las tiras a la Papelera; cada grupo conserva siempre al menos una copia.
- **Mapa de almacenamiento**: vista de bloques tipo WinDirStat que corre en segundo plano, sin frenar el escaneo normal. Los bloques más grandes ocupan más espacio, se colorean por tipo de archivo y puedes hacer clic para acercarte a una carpeta.
- **Limpieza guiada**: detecta temporales, cachés, instaladores viejos, volcados de errores y restos de actualizaciones. Los agrupa con su tamaño y puedes tirar un grupo entero a la Papelera con opción de deshacer.
- **Filtros y vista «Grandes y viejos»**: filtra la lista por tipo, tamaño mínimo y antigüedad, o pulsa **Grandes y viejos** para ver los archivos de 50 MB o más sin tocar durante más de un año.
- **Deshacer de la sesión con restauración real**: todo lo que tiras en la sesión aparece en la lista **Tirados hace poco**. Puedes devolver cualquier archivo o carpeta a su carpeta original desde la Papelera con **Restaurar**, **Restaurar todo** o la tecla `Z`.
- **Modo meta «liberar X GB»**: fija cuánto quieres liberar (escribe los GB o pulsa 1, 5 o 10 GB) y sigue una barra de progreso con lo tirado en la sesión, también desde duplicados y limpieza guiada. Al llegar a la meta FileToss te avisa.
- **Ajustes con 9 temas**: botón **Ajustes** en la barra superior para elegir entre Papel, Medianoche, Terminal, Sakura, Bosque, Océano, Atardecer, Arcade y Mono. Cada tema tiene su propia paleta, tipografía y formas; la elección se guarda en el dispositivo.
- **Interfaz en inglés y español**: selector **EN | ES** en la barra superior y en Ajustes, detección automática del idioma del navegador y preferencia guardada.
- **Tamaño real de cada carpeta**, ordenado de mayor a menor, con contadores de archivos y bytes en directo.
- **Vistas previas** de imágenes, videos con búsqueda de posición, audio, PDF, texto, contenido de archivos ZIP y miniaturas de carpetas.
- **Borrado seguro al PC**: todo va a la Papelera del sistema con opción de deshacer.
- **Protección integrada**: no se pueden tirar raíces de unidades ni carpetas críticas del sistema como `C:\Windows`.
- **Detección de archivos en la nube** (OneDrive y similares) para no confundir espacio real con espacio disponible solo en internet.
- **Teléfonos Android por USB** con escaneo progresivo y carpetas ocultas incluidas.
- **Funciona sin conexión**: no hay peticiones externas, ni CDN, ni telemetría.
- **Ejecutable único y ligero**: un solo archivo (el `.exe` de Windows pesa **1.73 MB**) con la interfaz, el icono y las fuentes incluidas.

---

## ⌨️ Controles

| Acción | Teclado | Ratón |
| --- | --- | --- |
| Tirar a la Papelera / borrar en teléfono | `←` o `A` | Botón **Tirar** |
| Conservar | `→` o `D` | Botón **Conservar** |
| Tarjeta anterior / siguiente | `↑` / `↓` o `W` / `S` | Botones de flecha |
| Abrir carpeta | `Enter` | Pulsa una carpeta |
| Subir un nivel | `Backspace` | Ruta superior |
| Cambiar lista / archivos más grandes | `Tab` | Botones de modo |
| Reproducir o pausar audio/video | `Espacio` | Vista previa |
| Mostrar en el Explorador | `E` | — |
| Abrir archivo | `O` | — |
| Deshacer última decisión | `Z` | — |
| Volver a analizar | `R` | — |
| Cancelar escaneo | `Esc` | Botón **Cancelar** |

---

## ⚙️ Cómo funciona por dentro

FileToss está escrito en **Rust** con integración nativa en Windows, Linux y macOS y un servidor local asíncrono. La interfaz, las fuentes y el icono se incrustan dentro del ejecutable, por lo que no necesita archivos externos ni conexión a internet.

### Rendimiento medido

Pruebas con la caché en caliente en Windows 10/11, mediana de 3 ejecuciones:

| Ubicación | Archivos | Bytes | Tiempo de FileToss |
| --- | ---: | ---: | ---: |
| `C:\Windows\System32` | 23.010 | 10,2 GB | **0,073 s** |
| `C:\Windows\WinSxS` | 125.797 | 18,6 GB | **3,664 s** |

### Decisiones técnicas

- **Escáner paralelo:** cada nivel de carpetas se recorre con **Rayon**; los contadores de progreso usan atómicos sin bloqueo y el montículo de los 500 archivos más grandes filtra sin tomar cerrojos para archivos pequeños.
- **Integración nativa:** en Windows usa la API de Windows (`SHFileOperationW`, `SHQueryRecycleBinW`, `GetDiskFreeSpaceExW`, `ShellExecuteW` y **Windows Portable Devices (WPD/MTP)** para teléfonos). En Linux usa la especificación de la Papelera de escritorio (`.trashinfo`), `df` y `xdg-open`. En macOS usa `~/.Trash` y `open`.
- **Servidor local:** **Tokio** (2 hilos de trabajo) + **Axum**. Los archivos grandes se transmiten en streaming con control de flujo, no se copian enteros a memoria, y se admite `Range` para audio, video y PDF.
- **Dependencias ligeras:** el lector de ZIP/ZIP64 es propio, la tabla de tipos MIME es fija, los recursos web se incrustan con `include_bytes!` y las fuentes son solo latinas.
- **Ejecutable pequeño:** `lto = "fat"`, una unidad de compilación, `panic = "abort"` y `strip = true`. Resultado: **1,73 MB**.
- **Reglas del producto:** borrado gratuito e ilimitado, sin cuentas ni licencias, protección de rutas del sistema, detección de archivos en la nube y borrado a la Papelera.

### Privacidad y seguridad

- Escucha solo en `127.0.0.1`; nadie de fuera de tu PC puede conectarse.
- Rechaza cabeceras `Host` extranjeras, peticiones de otros sitios y escrituras sin la cabecera `X-FileToss: 1`.
- Límite de cuerpo de 64 KiB, cabeceras `nosniff` y `no-referrer`.
- Los nombres y contenidos de tus archivos nunca salen del equipo; la aplicación no hace peticiones a internet.
- No hay cuentas, licencias ni telemetría.

---

## 📁 Estructura del proyecto

```text
FileToss/
├─ dist/
│  └─ FileToss.exe         Ejecutable de Windows listo para usar (1,73 MB)
├─ assets/
│  └─ icon.png             Icono de la aplicación
├─ static/                 Interfaz web incrustada en el ejecutable
│  ├─ index.html
│  ├─ app.css
│  ├─ app.js
│  ├─ favicon.ico          Icono multiuso (16–256 px)
│  └─ fonts/               Fuentes locales (Big Shoulders + IBM Plex)
├─ src/
│  ├─ main.rs              Arranque, puerto, navegador y servidor Tokio
│  ├─ api.rs               Rutas, seguridad, JSON, streaming y Range
│  ├─ scan.rs              Escáner local paralelo con Rayon
│  ├─ phone.rs             Soporte nativo MTP/WPD (Windows)
│  ├─ phone_stub.rs        Sin teléfonos en Linux y macOS
│  ├─ shell.rs             Papelera, unidades, Explorador y abrir archivos
│  ├─ peek.rs              Vistas previas, ZIP/ZIP64 y texto
│  ├─ mime.rs              Tabla fija de tipos MIME
│  ├─ safety.rs            Rutas protegidas y reglas de Android
│  ├─ model.rs             Modelos JSON y top-500
│  ├─ static_files.rs      Recursos web embebidos
│  └─ util.rs              Rutas y utilidades
├─ build.rs                Inserta el icono y datos en el .exe
├─ build.bat               Compila y copia a dist\FileToss.exe
├─ Cargo.toml / Cargo.lock
├─ README.md
└─ LICENSE
```

---

## 🛠️ Compilar desde el código

Solo necesitas **Rust**. En Windows, el objetivo MSVC y los **Visual Studio Build Tools / Windows SDK** (para el icono del ejecutable). En Linux, un enlazador C estándar (`gcc` o `clang`). En macOS, las **Command Line Tools** de Xcode.

```sh
cargo run --release
```

Para compilar en tu sistema:

```sh
cargo build --release
```

En Windows, para dejar además el ejecutable listo en `dist\FileToss.exe`:

```bat
build.bat
```

El flujo de **GitHub Actions** (`.github/workflows/release.yml`) ejecuta las pruebas y compila los binarios de Windows, Linux y macOS; al subir una etiqueta `v*` publica la release con `FileToss.exe`, `FileToss-linux-x86_64`, `FileToss-macos-x86_64` y `FileToss-macos-arm64`.

Si no tienes `rc.exe` disponible, la compilación sigue funcionando y solo omite el icono incrustado con un aviso.

### Variables de entorno

| Variable | Uso | Valor por defecto |
| --- | --- | --- |
| `FILETOSS_PORT` | Puerto local de la interfaz | `8765` |
| `--no-browser` | Arranca sin abrir el navegador | desactivado |

Ejemplo para usar otro puerto:

```bat
set FILETOSS_PORT=9000
dist\FileToss.exe --no-browser
```

### Pruebas

```sh
cargo test
```

Incluye **17 pruebas unitarias** (rangos HTTP, seguridad de rutas, escáner y lector ZIP/ZIP64). Además, una ejecución automatizada en Chrome comprueba la interfaz en inglés y español, el escaneo real y la vista de resultados.

---

## 🔌 API local

La interfaz incluida usa estos endpoints y campos JSON:

`GET /api/info`, `GET /api/phones`, `GET /api/scan/status`, `GET /api/dupes/status`, `GET /api/peek?path=...`, `GET /api/file?path=...` (con `Range`), `POST /api/scan`, `POST /api/scan/cancel`, `POST /api/dupes`, `POST /api/dupes/cancel`, `POST /api/trash`, `POST /api/restore`, `POST /api/reveal`, `POST /api/open`, `POST /api/empty-bin`.

Todos los `POST` requieren la cabecera `X-FileToss: 1`. No hay límite diario ni licencias: borrar es gratis e ilimitado.

---

## 🧯 Preguntas frecuentes

**No se abre el navegador.** Entra manualmente a `http://127.0.0.1:8765`. Si cambiaste el puerto con `FILETOSS_PORT`, usa ese número.

**Dice que el puerto está en uso.** Otro programa está usando el puerto 8765. Cierra ese programa o arranca FileToss con `set FILETOSS_PORT=9000` y `dist\FileToss.exe`.

**Un archivo no se deja borrar.** Puede estar abierto en otro programa o estar protegido por el sistema. Cierra el programa que lo usa e inténtalo de nuevo.

**¿Hay límite de borrado?** No. FileToss es gratis y puedes borrar todo lo que quieras, sin cuenta ni licencia.

**¿Puedo usarlo sin internet?** Sí. FileToss no necesita conexión para analizar, previsualizar ni borrar.

---

## 📄 Licencia y créditos

- Código bajo licencia **[MIT](LICENSE)**.
- Fuentes incluidas: **Big Shoulders Display** e **IBM Plex Mono / Sans Condensed**, bajo SIL Open Font License.
- Icono de la aplicación: papelera negra y flecha roja sobre papel crema, a juego con la paleta editorial de la interfaz.
- FileToss está escrito en Rust.
