# Etapas 19–21 — Entrada MIDI y grabación

**Actualización 2026-11-29:** entrega publicada en `99c92e2`, con CI Linux y
Windows correcta para ese SHA. El [cierre de consolidación](cierre-19-21.md)
registra los ajustes posteriores; los resultados y artefactos de este reporte
conservan su fecha y revisión originales.

Fecha de inicio: 2026-11-28. Base `ca4d7d6` (exportación MIDI publicada).
El usuario autorizó continuar las tres etapas del plan: MIDI en vivo, grabación
MIDI al piano roll y captura de audio a WAV.
Confirmó después **«Sin controlador; solo pruebas sintéticas y enumeración»**.
La aceptación de esta entrega se limita expresamente a ese alcance; no se abre
una toma física de micrófono ni se presenta hardware MIDI como comprobado.

## Estado implementado

| Etapa | Implementación                                                                                                                                                  | Aceptación pendiente/limitada                                                                                        |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| 19    | Adaptador midir, IDs de puertos, canal/pista, timestamps, cola acotada y monitor de senoide; cierre y fallo con liberación de voces.                            | No hay puertos MIDI inventariados: no se simula una prueba física de teclado.                                        |
| 20    | Conteo previo visual, captura ligada a frames/transporte, 64 notas, revisión/aceptación/descarte, cuantización explícita y preservación del resto del proyecto. | La interpretación física depende de un controlador/puerto virtual disponible.                                        |
| 21    | Entrada CPAL, formato explícito, WAV float32 finito, ring y trabajador de disco, finalizar/cancelar y preparación portable como sample.                         | Micrófono Realtek estéreo 48 kHz enumerado; sin captura física de micrófono autorizada/ejecutada en esta aceptación. |

[Contrato](../docs/recording-contract.md),
[guía](../howToRunThis/19-entradas-y-grabacion.md) y
[fixture reproducible](../crates/daw-cli/examples/recording_fixture.rs).

## Decisiones y límites

- `midir = 0.11.2` está fijado y detrás de `native-midi`; CPAL sigue en 0.18.2.
  Desktop habilita ambos; headless evita librerías nativas. Hound se reutiliza
  para captura en daw-audio y los lockfiles se actualizan por esa dependencia MIDI.
- Monitor vacío de piano: conserva documento y usa tempo/mezcla estática; no
  reproduce sus notas ni curvas/bucles. Sustain y otros controles se cuentan e ignoran.
- Eventos Copy en ring de 512, presupuesto de 128 por callback; aplicación por
  frame, sin temporizador UI. La calibración de timestamps software no demuestra
  latencia acústica. La comprobación de puertos es de control, con los límites
  de bloqueo de una API/driver del sistema documentados.
- Una toma pendiente, hasta 64 notas en su pista. Errores bloquean aplicar;
  un proyecto cambiado invalida aceptación, sin modificar sus notas. Requiere
  audio cerrado para aceptar y solo se cambia la fila elegida. JSON sigue en v6.
- Captura de hasta 10 segundos/1048576 frames, mono/estéreo sin resampling,
  monitorización de entrada ni compensación automática. SPSC de 32768 samples,
  buffer de escritura 64 KiB, flush/finalización fuera del callback.
- Destinos exclusivos, rechazo temprano de archivos existentes antes de abrir
  micrófono, cancelación/error con retirada del nuevo archivo parcial y cierre
  de callbacks antes de liberar buffers. Un WAV ya completado no se borra al
  cancelar después. Preparar un sample es una acción explícita separada.

## Verificación local

Las suites dedicadas comprueban notas/ticks/PCM entre bloques 1/127/256/4096,
conteo previo, capacidad, duplicados, saturación/desconexión, receipts y proyecto
intacto antes de aceptar. Los tests de captura comprueban estéreo distinto,
frontera finita, finalizar/cancelar, errores de stream/ring, no finitos/alineación,
no sobreescritura y preparación/guardado portable como asset.

Dos pruebas instrumentadas comprueban cero asignaciones/liberaciones durante el
procesamiento MIDI con presión de colas y durante la producción de captura con
ring lleno. IPC mock y frontend cubren solicitudes estrictas, permisos, identidad
decimal, polling y acciones explícitas. El primer test nuevo del hook usaba un
snapshot de cierre con secuencia vieja; se corrigió el fixture para respetar el
orden de observaciones que exige la aplicación.

El primer check completo encontró dos regresiones de conteo de liberaciones en
el cierre de launcher/arreglo: el estado MIDI se había añadido como otra caja
en heap. Se integró dentro del procesador propietario; los 64 tests de audio
con `native-audio,rt-diagnostics` pasaron después sin modificar las aserciones
históricas de memoria. La pasada final del check registra la revisión corregida.
Una pasada posterior coincidió con la GUI abierta y Windows rechazó reemplazar
`rust-daw-desktop.exe`. Se cerró la ventana y se congeló una copia del binario
probado para separar su aceptación de las recompilaciones de cargo/clippy.

El fixture `target/stages19-21/fixture` produce tres notas (60/64/67) en la tercera
pista con un compás de conteo previo, además de un WAV estéreo sintético de
2048 frames a 8 kHz, pico 0.25 y cero muestras perdidas. El JSON con sample se
guarda mediante el adaptador portable real. No se llama a esa señal micrófono.

Resultados finales correctos en el alcance acordado:

| Comprobación     | Resultado                                                                                                                                                                                                             |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `npm run check`  | Pasada completa correcta tras resolver la regresión de ownership y el bloqueo del ejecutable. Incluye bindings, TypeScript, lint/formato, build, nueve escenarios CLI, Rust headless/workspace/diagnósticos y clippy. |
| Frontend         | 120 pruebas correctas; panel, contratos del cliente y flujo real del hook con polling/aceptación explícita.                                                                                                           |
| Release dedicado | 10 contratos de audio/aplicación/CLI y 4 tests de procesamiento/memoria correctos. No se suman a otras pasadas como cobertura independiente.                                                                          |
| Build desktop    | Debug con frontend incorporado, sin instalador; copia del ejecutable congelada para su aceptación y empaquetado.                                                                                                      |
| WebView2         | Cuatro capturas, enumeración y errores/gates reales, proyecto portable y WAV GUI/CLI idéntico; 0 frames físicos capturados.                                                                                           |

Logs y resultados por comando en `target/stages19-21`, con manifiesto de fuentes,
capturas, binarios y paquete en `progress/evidencia-entradas-grabacion-19-21.json`.
Los warnings conocidos de ts-rs sobre atributos serde siguen separados de la
validación estricta comprobada en runtime. Los gates release se agregaron a ambos
jobs de CI; no se atribuye un resultado remoto a la revisión local sin publicarla.

## Interfaz real

WebView2 compilado verificó enumeración, bloqueos al no existir puertos MIDI,
selección automática del formato compatible de entrada, error de destino
existente antes de abrir micrófono y limpieza al fallar un dispositivo ausente.
El documento conservó su contenido. Reabrió/guardó el proyecto generado por el
fixture y su exportación WAV coincidió con CLI release a bloques 256/127:
**769988 bytes**, SHA-256
`63289222e1e036c74e7c34a4e324e788aa414eff716489a0ff0847f3f0df0053`.

Las imágenes muestran controles configurados **antes de grabar**, con 0 frames;
no representan una toma física. Capturas 1000/360 revisadas visualmente, sin
overflow horizontal ni controles recortados:

![Puertos y monitor MIDI: estado real sin controlador disponible](../docs/screenshots/recording-midi-1000.png)

![Captura WAV configurada a 48 kHz estéreo, todavía sin grabar](../docs/screenshots/recording-audio-1000.png)

[MIDI 360](../docs/screenshots/recording-midi-360.png) ·
[Audio 360](../docs/screenshots/recording-audio-360.png).
[Metadatos y alcance confirmado](../docs/screenshots/recording-inputs.json).

## Entrega portable

`target/stages19-21/AudioMOTORR-input-recording-preview-win-x64.zip` incluye GUI
debug, CLI release con entrada MIDI/audio, guía/contrato, ejemplos JSON/MIDI/WAV
sintéticos, fixture completo con assets portables, capturas, resultados y sumas
SHA-256. Requiere Windows x64 y WebView2. El ZIP se extrae en una ruta con espacios
y se repite el flujo GUI/CLI con esos binarios, conservando la limitación a
enumeración y señales sintéticas. El hash y cada archivo verificado quedan en
`target/stages19-21/package-manifest.json`; la aceptación extraída está en
`target/stages19-21/extracted-desktop/latest.json`.

## Hardware y continuidad

La enumeración MIDI dentro del entorno restringido agotó el timeout. Repetida
fuera de él devolvió correctamente `[]`. CPAL enumeró
**Microphone Array (2- Realtek(R) Audio)**, estéreo a **48000 Hz**, con soporte f32/i16
entre sus formatos. Enumerar no graba datos. No hay evidencia de teclado ni de
captura acústica/loopback física en esta aceptación.

Se puede continuar con pistas de audio/edición de regiones después de revisar
este incremento y cerrar las comprobaciones físicas disponibles. Efectos/ruteo,
mapas de tempo, plugins y time stretching mantienen alcance posterior.
