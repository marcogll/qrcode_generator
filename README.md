<p align="center">
  <a href="./">
    <picture>
      <source
        media="(prefers-color-scheme: dark)"
        srcset="assets/icon-light.png">
      <source
        media="(prefers-color-scheme: light)"
        srcset="assets/icon-1024.png">
      <img
        src="assets/icon-1024.png"
        width="110"
        alt="QR Style">
    </picture>
  </a>
</p>

<h1 align="center">QR Style | Generador de QR con estilo</h1>


[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

<p align="center">
  App nativa para macOS y CLI para crear códigos QR personalizados con formas, ojos, degradados y logo central. El SVG es la única fuente de verdad.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-3a3a3a?style=flat-square&logo=rust&logoColor=white">
  <img src="https://img.shields.io/badge/GPUI-3a3a3a?style=flat-square">
  <img src="https://img.shields.io/badge/macOS_12+-3a3a3a?style=flat-square&logo=apple&logoColor=white">
  <img src="https://img.shields.io/badge/SVG-3a3a3a?style=flat-square&logo=svg&logoColor=white">
  <img src="https://img.shields.io/badge/PNG-3a3a3a?style=flat-square">
  <img src="https://img.shields.io/badge/CLI-3a3a3a?style=flat-square&logo=gnubash&logoColor=white">
  <img src="https://img.shields.io/badge/rqrr-3a3a3a?style=flat-square">
</p>

<p align="center">
  <a href="../../releases/latest">
    <img src="https://img.shields.io/badge/Descargar_para_macOS-.dmg-2ea44f?style=for-the-badge&logo=apple&logoColor=white" alt="Descargar QR Style para macOS">
  </a>
  <a href="../../releases/latest">
    <img src="https://img.shields.io/github/v/release/marcogll/qrcode_generator?style=for-the-badge&label=release" alt="Última release">
  </a>
</p>

<p align="center">
  <a href="#características">Características</a> ·
  <a href="#instalación">Instalación</a> ·
  <a href="#uso-rápido">Uso</a> ·
  <a href="#cli">CLI</a> ·
  <a href="#desarrollo">Desarrollo</a>
</p>

---

## Características

- **10 tipos de contenido**: URL, texto, vCard 3.0, WiFi, correo, teléfono, SMS, WhatsApp, ubicación y evento de calendario (vCalendar).
- **8 formas de cuerpo**: cuadrado, puntos, redondeado conectado, barras horizontales, barras verticales, rombo, esquinas cortadas y líquido.
- **8 marcos de ojo** (cuadrado, redondeado, círculo, hoja en cuatro orientaciones y cuadrado con hueco circular) y **5 pupilas** (cuadrada, redondeada, círculo, rombo y hoja).
- Colores independientes para cuerpo, marco, pupila y fondo; fondo transparente; degradado lineal o radial de dos colores con ángulo 0–360°.
- Logo central PNG/JPEG/WebP/SVG, tamaño 10–30 %, margen despejado 0–3 módulos, forma del área despejada y recorte opcional. Los SVG se sanean y se rechazan scripts o referencias externas.
- Corrección de errores L/M/Q/H; con logo se fuerza **H**.
- Zona silenciosa 0–6 módulos (2 por defecto).
- Vista previa en vivo sobre tablero de ajedrez, con bytes, versión, módulos, contraste WCAG y avisos.
- **Verificación de lectura con rqrr** tras 300 ms sin cambios, con indicador verde/rojo y causa probable cuando falla.
- Exportación **SVG** y **PNG** (512, 1024, 2048, 4096 o tamaño personalizado) y copia del SVG al portapapeles.
- Presets en JSON compartidos con la CLI, preset integrado «Telegram» e historial de las últimas 20 exportaciones.
- Interfaz en español, modo claro/oscuro según el sistema y atajos de teclado.
- CLI con `clap`, estilos globales y procesamiento por lotes desde CSV.

## Instalación

### Descargar la app

Descarga el `.dmg` más reciente desde [Releases](../../releases/latest) — enlace directo: [`QR-Style.dmg`](../../releases/latest/download/QR-Style.dmg) — ábrelo y arrastra **QR Style** a la carpeta Aplicaciones.

La app se firma de forma ad hoc. Si macOS la bloquea la primera vez, haz clic derecho sobre ella y elige **Abrir**, o elimina la cuarentena:

```bash
xattr -dr com.apple.quarantine "/Applications/QR Style.app"
```

### Compilar desde el código

Requisitos:

- macOS 12 o superior.
- Rust estable reciente.
- Para empaquetar: `iconutil`, `sips`, `hdiutil` y `codesign` (vienen con macOS).

```bash
git clone <tu-repositorio>
cd qr_gen

# App de escritorio
cargo run -p qrstyle-gui

# Empaquetar .app + .dmg universal
./scripts/package-macos.sh
open "dist/QR Style.dmg"
```

GPUI se compila con la feature `runtime_shaders`, así que **no hace falta el compilador Metal de Xcode**. Si trabajas en el código de GPUI y quieres shaders en tiempo de compilación, instala las Command Line Tools completas.

Si están instalados los objetivos `aarch64-apple-darwin` y `x86_64-apple-darwin`, el script genera un binario universal con `lipo`:

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

## Uso rápido

1. Elige el tipo de contenido y rellena los campos.
2. Ajusta forma, ojos, colores, degradado y logo en **Estilo**.
3. Revisa la vista previa y el estado de lectura.
4. Exporta el SVG o el PNG con los botones de la barra superior.

La vista previa se genera con el **mismo SVG** que se exporta, así que lo que ves es exactamente lo que obtienes.

### Atajos de teclado

| Atajo | Acción |
| --- | --- |
| `⌘S` | Exportar SVG |
| `⇧⌘S` | Exportar PNG |
| `⌘C` | Copiar el SVG (salvo cuando el foco está en un campo de texto) |
| `⌘Q` | Salir |

## Tipos de contenido

| Tipo | Subcomando CLI | Campos principales |
| --- | --- | --- |
| URL | `url` | `url` |
| Texto | `text` | `text` |
| vCard 3.0 | `vcard` | nombre, apellidos, empresa, puesto, teléfono, correo, web, notas |
| WiFi | `wifi` | SSID, contraseña, seguridad, red oculta |
| Correo | `email` | destinatario, asunto, cuerpo |
| Teléfono | `phone` | número |
| SMS | `sms` | número, mensaje |
| WhatsApp | `whatsapp` | número, mensaje |
| Ubicación | `geo` | latitud, longitud |
| Evento | `event` | título, inicio, fin, ubicación, descripción |

Los textos se escapan según el estándar de cada formato (vCard, vCalendar, `mailto:`, `geo:`, etc.). Si el QR supera la versión 20, la interfaz avisa de que será muy denso.

## Estilos

### Cuerpo

`square`, `dots`, `connected`, `bars_horizontal`, `bars_vertical`, `diamond`, `cut_corners`, `liquid`.

La forma `dots` permite ajustar la escala del punto entre 0,6 y 1,0.

### Ojos

Marcos: `square`, `rounded`, `circle`, `leaf_tr`, `leaf_tl`, `leaf_br`, `leaf_bl`, `square_hole`.

Pupilas: `square`, `rounded`, `circle`, `diamond`, `leaf`.

### Color y degradado

- Cuerpo, marco, pupila, fondo y fondo del logo se editan por separado.
- El marco y la pupila heredan el color del cuerpo si se dejan vacíos.
- Fondo transparente para exportar SVG/PNG sin fondo.
- Degradado lineal o radial con dos colores, ángulo 0–360° y vista previa en miniatura.
- Con **fondo transparente** se omite el fondo propio del logo para no dejar un círculo opaco.
- La interfaz avisa si el contraste WCAG es bajo.

### Logo

- Formatos: PNG, JPEG, WebP y SVG.
- Tamaño del 10 al 30 % del ancho del código.
- Margen despejado de 0 a 3 módulos.
- Forma del hueco: círculo, redondeado, cuadrado o sin hueco.
- Recorte del logo: ninguno, círculo o redondeado.
- Fondo opcional detrás del logo.
- Los SVG se sanean: se rechazan scripts, manejadores de eventos y recursos externos.

Cuando hay logo se fuerza la corrección de errores **H** y se avisa si el área despejada supera el 30 % de los módulos. Si el QR es transparente, el fondo del logo no se dibuja: así el SVG y el PNG conservan la transparencia real.

## Exportación

| Formato | Detalles |
| --- | --- |
| SVG | Documento vectorial completo, con zona silenciosa y estilos embebidos |
| PNG | 512, 1024, 2048, 4096 o tamaño personalizado |
| Portapapeles | Copia el SVG generado |

El SVG es la fuente de verdad: la vista previa, la verificación con rqrr y los PNG se rasterizan desde ese mismo documento. Los logos se incrustan como data URI para que el SVG sea autocontenido.

## Verificación con rqrr

La app y la CLI verifican el SVG rasterizándolo y decodificándolo con rqrr.

rqrr exige esquinas exteriores casi rectas en los patrones localizadores, por lo que los marcos decorativos (círculo, hoja, etc.) se comprueban sobre una variante canónica con marcos cuadrados. Cuando eso ocurre, la interfaz lo indica con una nota: el QR decorativo se exporta tal cual, pero la lectura se verifica sobre la variante equivalente.

## Presets e historial

Los presets y el historial se comparten entre la app y la CLI:

```text
~/Library/Application Support/qrstyle/
├── presets/        # un JSON por preset
└── history.json    # últimas 20 exportaciones
```

- Preset integrado: **Telegram**.
- Guarda el estilo actual con un nombre desde la app.
- Restaura entradas del historial con un clic.
- `qrstyle presets` lista los presets integrados y guardados.

## CLI

Los argumentos de estilo y salida son globales: pueden ir antes o después del subcomando.

```bash
# URL con degradado y varios tamaños PNG
cargo run -p qrstyle-cli -- url "https://ejemplo.com" \
  --shape dots --dot-scale 0.9 \
  --eye-frame rounded --eye-pupil circle \
  --gradient linear --gradient-color1 "#4F46E5" --gradient-color2 "#EC4899" \
  --angle 135 --quiet-zone 2 --ecc H \
  --out ./salida/url --sizes 512,1024,2048

# vCard
cargo run -p qrstyle-cli -- vcard \
  --first-name "Ana" --last-name "García" \
  --company "Estudio Creativo" --job-title "Diseñadora" \
  --email "ana@ejemplo.com" --website "https://ejemplo.com" \
  --out ./salida/ana

# WiFi con preset integrado
cargo run -p qrstyle-cli -- wifi --ssid "Mi red" --password "secreto" \
  --preset telegram --out ./salida/wifi

# Solo SVG, sin verificación
cargo run -p qrstyle-cli -- text "Hola mundo" \
  --format svg --verify false --out ./salida/hola
```

`--format` acepta `svg`, `png` o `both` (por defecto `both`). `--verify` acepta `true`/`false` y comprueba con rqrr que el QR se lee y coincide con el contenido.

### Lote desde CSV

El CSV debe empezar por el encabezado `tipo,contenido,archivo`; `archivo` es el nombre base, sin extensión. Si el contenido lleva comas, entrecomilla el campo según las reglas habituales de CSV.

```csv
tipo,contenido,archivo
url,https://ejemplo.com,portada
text,Reunión a las 10:00,recordatorio
phone,+525512345678,telefono
sms,+525512345678|Hola desde QR Style,sms-ana
whatsapp,5215512345678|Hola vi tu QR,whatsapp
email,hola@ejemplo.com|Asunto|Cuerpo del mensaje,correo
wifi,Mi red|secreto|WPA|false,wifi-oficina
geo,"19.4326,-99.1332",ubicacion
vcard,"{""type"":""vcard"",""first_name"":""Ana"",""last_name"":""García""}",ana
event,"{""type"":""event"",""title"":""Lanzamiento"",""start"":""2026-12-07T18:00:00"",""end"":""2026-12-07T20:00:00""}",evento
```

```bash
cargo run -p qrstyle-cli -- batch lista.csv --preset telegram --out-dir ./qrs
```

Para `sms`, `whatsapp`, `email`, `wifi` y `geo`, los campos se separan con `|`. `vcard` y `event` reciben un objeto JSON serializado con el mismo formato que usa la app.

## Estructura del proyecto

```text
qrstyle-core/   motor: contenido, matriz, estilos, SVG, rasterizado, rqrr, presets
qrstyle-cli/    CLI con clap; comparte el motor y los presets
qrstyle-gui/    app nativa GPUI (interfaz en español)
assets/         icono de la app (SVG, PNG 1024 y 1024 claro, ICNS)
scripts/        empaquetado .app/.dmg y generación del icono
```

## Desarrollo

```bash
# App de escritorio
cargo run -p qrstyle-gui

# Pruebas del workspace
cargo test --workspace

# Formato
cargo fmt --all --check

# CLI
cargo run -p qrstyle-cli -- --help

# Icono (solo si cambias assets/icon-1024.png o assets/icon.svg)
./scripts/make-icon.sh
```

Para empaquetar la app y el DMG:

```bash
./scripts/package-macos.sh
```

Los artefactos quedan en `dist/` (`QR Style.app` y `QR Style.dmg`). Esa carpeta está excluida de Git; adjunta el DMG a la release de GitHub.

## Pruebas

Las pruebas del motor cubren:

- Construcción de contenido con acentos y caracteres especiales.
- Máscara de vecinos para formas conectadas.
- Limpieza de módulos bajo el logo.
- Ida y vuelta de lectura con rqrr para combinaciones de forma × marco × logo y de pupilas.
- Snapshots SVG de los estilos principales.
- Pruebas de la CLI y de la interfaz (estado inicial, validación de tamaños y nombres).

```bash
cargo test --workspace
```

## Fuera de alcance en la v1

Códigos de barras, QR dinámicos, cuentas de usuario, nube y estadísticas de escaneo.

## Créditos

- [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) y [gpui-component](https://github.com/longbridge/gpui-component) para la interfaz nativa.
- [qrcode](https://crates.io/crates/qrcode) para la matriz QR.
- [resvg](https://github.com/linebender/resvg) y [usvg](https://github.com/linebender/resvg) para el renderizado SVG.
- [rqrr](https://crates.io/crates/rqrr) para la verificación de lectura.
- [Lucide](https://lucide.dev) para los iconos de la interfaz (ISC; licencia en `qrstyle-gui/assets/icons/LICENSE`).

## Licencia

MIT. Consulta [LICENSE](LICENSE).
