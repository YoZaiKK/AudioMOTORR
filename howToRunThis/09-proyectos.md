# Guardar, abrir y exportar un beat

La etapa 12 introdujo proyectos JSON v1 y exportación del beat completo.
13.3.b lee v1/v2 y guarda siempre en **v2**, conservando clips/escenas y patrón.
Abrir un v1 no lo reescribe; su siguiente guardado lo actualiza a v2, que una
versión antigua de la app con lector solo v1 rechazará. Consulta
el [contrato](../docs/project-format.md) y el
[reporte de etapa 12](../progress/etapa-12-persistencia-exportacion.md), junto al
[avance de escenas](../progress/etapa-13-proyectos-escenas.md).
El flujo visual requiere escritorio; el modo navegador es una vista de interfaz.

## Crear y guardar

1. Carga tus WAV en los slots del sampler y edita las cuatro filas de pasos.
   El proyecto conserva el patrón, BPM seleccionado, gain/pan/mute de cuatro
   canales y rutas de los 16 slots. Los archivos originales deben seguir
   accesibles al guardar; el PCM retenido para reproducir no es un archivo fuente.
2. En **Proyecto y exportación**, escribe el título y una ruta de archivo,
   por ejemplo `C:\Music\mi-beat.json`. La carpeta padre debe existir.
3. Pulsa **Guardar proyecto**. Se crea una carpeta de samples junto al JSON y
   se guardan referencias relativas. Puedes mover la carpeta del proyecto
   completa a otra ubicación. El título se confirma junto con el guardado.
4. Guardar de nuevo sobre el proyecto actual lo actualiza. Para sobrescribir
   otro archivo debes marcar **Reemplazar otro archivo existente**. Cambiar la
   ruta permite guardar una copia. Se conservan carpetas de assets anteriores
   para no romper otros documentos que las referencien; no se borran automáticamente.

Guardar puede hacerse durante la reproducción y toma el documento seleccionado,
incluidas ediciones aceptadas aún pendientes de aplicar al motor. No cambia el
audio en curso. **Consultar proyecto** actualiza el estado sin borrar tus
borradores de título/ruta. El indicador distingue cambios pendientes y guardado.

## Abrir y volver a reproducir

La barra superior ofrece **Abrir…** y **Guardar…**. Llevan a **Archivos** y
colocan el foco en la ruta de proyecto o en el título, respectivamente. Al abrir
un proyecto, **Editor** muestra el modo guardado en el archivo.

1. Cierra audio y cancela/descarta cualquier preparación pendiente.
2. Indica la ruta del JSON y pulsa **Abrir proyecto**. Se valida todo antes de
   sustituir el documento. Versiones desconocidas, archivos inválidos y samples
   ausentes muestran un error y conservan la selección anterior.
   Si hay cambios sin guardar, puedes **Guardar y abrir**, **Descartar y abrir**
   o **Cancelar**. Guardar usa la ruta del proyecto actual o pide un archivo
   nuevo para el primer guardado. Si guardar falla, sigues en el proyecto actual
   con las ediciones disponibles para corregir o volver a intentar.
3. Revisa los samples en el desplegable del proyecto. Elige frecuencia y canales
   compatibles con sus WAV y pulsa **Preparar samples del proyecto**.
4. Cuando el banco esté listo, selecciona **Inicializar secuenciador** en el
   sampler y después **Play**. Abrir y preparar no abren audio automáticamente.

El proyecto no guarda dispositivo, posición de reproducción, voces, medidores,
IDs de comandos ni volumen master transitorio. Los samples no se remuestrean;
su frecuencia debe coincidir con la salida. Mono se admite en salida estéreo;
una fuente estéreo no se convierte a salida mono.

## Exportar el beat

Indica un WAV nuevo, compases, frecuencia/canales y el final deseado. Pulsa
**Exportar beat**. La operación usa un motor independiente, con el patrón,
mezcla y BPM seleccionados en modo patrón, y mantiene la reproducción actual.
Si el documento está en modo launcher, exporta la escena inicial guardada.

- **Completar colas de samples:** termina los compases, deja de programar notas
  y completa los samples activos. La duración puede superar los compases.
- **Cortar al final de los compases:** escribe exactamente los frames musicales,
  sin añadir cola ni fundido automático.

El resultado es float32 y no sobrescribe un WAV existente. Los frames musicales,
de cola y totales se muestran con los contadores de notas. Si se llenan las 16
voces se aplica la misma política de rechazo de notas nuevas que en reproducción.
Un sample ausente utilizado por el patrón impide crear el WAV. Los errores de
escritura/finalización informan si puede quedar un archivo parcial.

Desde PowerShell, sin abrir audio ni crear un servicio vivo:

```powershell
cargo run -p daw-cli --no-default-features --locked -- project-check --project C:\Music\mi-beat.json
cargo run -p daw-cli --no-default-features --locked -- export-beat --project C:\Music\mi-beat.json --output C:\Music\mi-beat.wav --bars 4 --tail finish --block-size 127 --sample-rate 48000 --channels 2
```

## Exportar una escena por CLI

`export-beat --scene 0..15` selecciona una escena explícita, incluso si el modo
guardado es patrón. Sin esa opción se usa el modo y la escena inicial del JSON.
La escena empieza desde silencio: Keep y Stop no activan filas. En un v1, la
migración crea la escena 0 a partir del patrón. No se exporta historial de lanzamientos.

```powershell
cargo run -p daw-cli --no-default-features --locked -- export-beat --project C:\Music\mi-beat.json --output C:\Music\escena-7.wav --scene 7 --bars 4 --tail finish --block-size 127 --sample-rate 48000 --channels 2
```

Las APIs Rust ya coordinan sesiones y edición/lanzamiento de clips en 13.3.c;
su exposición en la interfaz sigue pendiente en 13.3.d. Los controles actuales
muestran el patrón heredado y exigen modo Pattern para editarlo/inicializarlo;
abrir/guardar conserva los campos nuevos internamente. Las escenas ya se pueden
exportar desde archivos v2 mediante CLI o la API Rust.

Las [capturas normal](../docs/screenshots/stage12-project-wide.png) y
[estrecha](../docs/screenshots/stage12-project-narrow.png) documentan el flujo
real de WebView2. La prueba guardó, abrió y exportó sin inicializar audio;
no es una observación auditiva.

La edición desktop de clips, el modo del proyecto y la escena inicial de exportación
se describen en la [guía de clips y escenas](10-clips-escenas.md).
