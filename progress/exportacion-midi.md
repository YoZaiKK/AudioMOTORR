# Exportación MIDI del piano — implementación y entrega

Fecha: 2026-11-28. Base de trabajo `560d965` (importación 18.1–18.4).
Se continúa la implementación local existente por indicación del usuario:
completar/revisar, verificar exportación/reimportación y preparar pruebas,
documentación y entrega. Este incremento no cambia el motor de audio ni JSON v6.

## Implementación

Exportador compartido de SMF1, conductor y cuatro pistas/canales, 96 PPQN,
tempo y compás constantes, duración completa y escritura exclusiva. Incluye
CLI con ayuda, DTOs/bindings, IPC/ACL y panel con revisión y aceptación de
redondeo. El backend revalida en cada escritura. Los solapamientos ambiguos
del mismo tono se bloquean antes de crear el archivo.

La revisión detectó que el importador anterior descartaba las pistas vacías.
Ahora reconoce pistas silenciosas SMF1 con un único prefijo inicial de canal,
duración positiva y sin eventos de canal/SysEx. Seleccionar las cuatro partes
exportadas conserva sus posiciones, incluso vacías. Otros tracks sin notas
mantienen el comportamiento anterior. Los slots internos se reasignan al
importar; mezcla, instrumento, curvas y bucles no forman parte del MIDI.

[Contrato](../docs/midi-export-contract.md),
[guía](../howToRunThis/18-exportacion-midi.md) y
[proyecto reproducible](../docs/examples/midi-export.json).

## Verificación

Las pruebas dirigidas de Rust e IPC pasan: cabecera/metadatos, acordes,
rearticulación, filas vacías, extremos de pitch/velocidad, duración máxima,
256 notas, tempo exacto/redondeado y aceptación explícita. Comprueban errores
antes de crear salida, no sobreescritura, rutas con espacios, CLI sin assets
WAV disponibles, conservación del documento guardado y transporte manual activo.

Las pruebas frontend cubren disponibilidad, revisión vigente, confirmación de
tempo, errores, invalidación de resultados y solicitudes serializadas a través
del hook real. La primera ejecución detectó una aserción nueva que esperaba
`playing` donde la UI muestra `Reproduciendo`; se corrigió la aserción.
El primer check completo detectó imports Node faltantes en el generador de
fixture; se corrigieron antes de la pasada final.

Resultados locales correctos:

| Verificación                                     | Resultado                                                                                                                                        |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `npm run check`                                  | Completo: bindings, TypeScript, lint/formato, 110 frontend, build, nueve escenarios CLI, Rust headless/workspace, diagnósticos/memoria y clippy. |
| Release `midi_contract` y `midi_export_contract` | 16 pruebas entre daw-app y daw-cli, sin dispositivos ni features nativas.                                                                        |
| IPC real con runtime mock                        | Exportación activa, solicitud estricta, documento intacto, revalidación y no sobreescritura, además de regresiones de importación y ACL.         |
| `npm run desktop:build -- --debug --no-bundle`   | App Windows/WebView2 compilada con frontend incorporado.                                                                                         |
| WebView2 real                                    | Revisión/redondeo, destinos existentes, preview obsoleto, solapamientos, modo incorrecto, cuatro partes y reimportación completa correctos.      |
| Exportación con audio activo                     | Speakers (2- Realtek(R) Audio), 48 kHz estéreo, transporte `playing` antes y después; sin modificar el proyecto.                                 |

Logs/resultados por comando en `target/midi-export`. La suite general incluye
pruebas repetidas por features; sus cantidades no se suman como cobertura distinta.
Se conservaron los warnings conocidos de ts-rs sobre `deny_unknown_fields`;
la deserialización estricta sí se comprueba en runtime. Los lockfiles se conservan.

## Aceptación y artefactos

Un decodificador independiente de bytes verifica la cabecera, cinco tracks,
prefijos de canal, note-offs antes de rearticulación y finales a 3072 ticks.
GUI y CLI release producen el mismo MIDI de **200 bytes**, SHA-256
`c9e05b0b215091b62f926066872b56c9213eae65e5b37d33afefe9745ba71e6f`.
La reimportación conserva las cinco notas y ocho compases, incluida la segunda
pista vacía. A 127.25 BPM el tempo codificado es 127.24993796565523 BPM.

Al normalizar únicamente tempo, curvas y bucles según las omisiones declaradas
del MIDI, el WAV antes/después coincide byte por byte con bloques 127/4096 a
8 kHz estéreo: **965732 bytes**, SHA-256
`4c0d0311399f1f3da8d687e7601870b65a1cecf6a77ce1eb240d0d343f33a396`.
La prueba nativa es funcional y breve; no mide rendimiento RT ni demuestra
continuidad acústica o escucha humana.

Capturas de WebView2 revisadas visualmente, sin overflow ni panel recortado:
[1000 píxeles](../docs/screenshots/midi-export-1000.png),
[360 píxeles](../docs/screenshots/midi-export-360.png).

![Exportación MIDI: revisión de canción completa y aceptación del redondeo de tempo](../docs/screenshots/midi-export-1000.png)

El panel muestra cinco notas y ocho compases, tempo original y codificado,
confirmación de redondeo y archivo de salida nuevo. La captura es de la app
compilada; la prueba de exportación con audio activo se registra por separado
en el manifiesto. [Metadatos de las capturas](../docs/screenshots/midi-export.json).

Paquete portable local:
`target/midi-export/AudioMOTORR-midi-export-preview-win-x64.zip`.
Incluye GUI debug, CLI release, JSON y MIDI de ejemplo, guía/contratos,
capturas, resultados y sumas SHA-256. Requiere Windows x64 y WebView2;
no es instalador. El manifiesto y la aceptación de la copia extraída en una
ruta con espacios quedan en `target/midi-export/package-manifest.json` y
`target/midi-export/extracted-desktop/latest.json`.

Reproducción desde la raíz, después de compilar GUI/CLI:

```powershell
powershell -NoProfile -File scripts/midi-export-desktop.ps1 -Cli target/midi-export/release-core/release/daw-cli.exe -Native -CaptureDocs
powershell -NoProfile -File scripts/package-midi-export.ps1
```

El runner usa archivos de salida nuevos; `-Native` reproduce brevemente el
piano. Sin ese flag comprueba todo el intercambio con audio cerrado. El empaquetador
exige un destino nuevo para evitar reemplazar entregas previas.

## Alcance

El usuario solicitó consolidar el incremento con documentación, imágenes, commit
y push. El [registro de entrega](entrega-exportacion-midi.md) distingue esta
publicación de la evidencia local capturada antes del commit y del paquete
portable, que conserva su versión de la documentación y hashes originales.
Los gates release de importación/exportación quedan en ambos jobs de CI; sus
resultados remotos se comprueban sobre el SHA publicado, sin anticiparlos.
Los [siguientes hitos propuestos](plan-siguientes-pasos.md) son entrada MIDI
en vivo, grabación MIDI y captura de audio. Mapas de tempo, plugins y pendientes
históricos de escucha conservan su alcance posterior.
