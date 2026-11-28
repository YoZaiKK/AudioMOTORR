# Entrega de exportación MIDI y documentación actualizada

Fecha: 2026-11-28. Base: `560d965d10511d90c9ccbe6316ce963035c78bec`.
El usuario solicitó actualizar `progress` y README con lo más reciente, agregar
imágenes/descripción, documentar las siguientes etapas y hacer commit y push.
La revisión de entrega será el commit que contiene este registro.

## Contenido de la revisión

- Exportador SMF1 compartido por aplicación, CLI e IPC; cinco tracks, cuatro
  canales de notas, 96 PPQN, tempo/compás constantes y duración completa.
- Panel de revisión, aceptación explícita del redondeo, rechazo de solapamientos
  ambiguos y destinos exclusivos; exportación durante audio activo.
- Reimportación de filas vacías identificadas mediante prefijo de canal, sin
  pérdida de su posición al seleccionar las cuatro partes en orden.
- Contrato, guía, ejemplos JSON/MIDI, fixtures, tests de backend/CLI/IPC/UI,
  capturas reales y scripts de aceptación/empaquetado.
- README con capacidades, descripción de la exportación, imágenes 1000/360,
  evidencia y tabla de siguientes hitos. `progress` y roadmap quedan alineados.

## Evidencia y límites

La [evidencia local original](evidencia-exportacion-midi.json) registra el check
completo con 110 frontend y 16 pruebas MIDI release, build Windows, GUI nativa,
exportación activa y paquete extraído. El código y las capturas de esa aceptación
se conservan; las actualizaciones posteriores de documentación se identifican
en el manifiesto de preparación en `target/midi-export/publication-preflight.json`.
Los logs detallados y binarios se mantienen en `target/midi-export`.

El paquete local original pesa **5646636 bytes**, con **16 archivos verificados**:
`AudioMOTORR-midi-export-preview-win-x64.zip`, SHA-256
`efb45a1a1df7910b72f6f46e370b38527d85c84b72da5ea683769446ccc3737a`.
Incluye GUI debug y CLI release; requiere Windows x64/WebView2. Su contenido
conserva la documentación de la aceptación inicial; esta revisión de Git añade
el plan y la presentación actualizados. No se publica un binario en GitHub Release.

MIDI conserva notas y tempo representable, con reconocimiento de sus límites.
No contiene mezcla, instrumento, automatización, bucles ni identidades internas
de edición. La reimportación respeta su política de reset de curvas/bucles.
La comprobación física breve no cierra requisitos históricos de escucha ni
demuestra rendimiento RT/continuidad acústica.

## Siguientes etapas propuestas

1. **19 — Entrada MIDI en vivo:** puertos, cola acotada con timestamps,
   monitorización del piano, cierre/desconexión sin notas atascadas.
2. **20 — Grabación MIDI:** armado/tomas alineadas al transporte, política de
   capacidad/bucles, aceptación o descarte y persistencia/exportación.
3. **21 — Captura de audio:** entrada mono/estéreo, WAV finito, buffers acotados,
   escritura fuera del callback y recuperación de fallos.

El [plan vigente](plan-siguientes-pasos.md) detalla las fases y criterios.
Su implementación no forma parte de esta revisión.

## Publicación y CI

El push solicitado se realizará a `origin/main`. Después se verifica que el SHA
de `HEAD` coincide con `refs/heads/main` del remoto y se consulta el workflow
**Core and desktop checks** para esa revisión. Los resultados y enlaces observados
se guardan en `target/midi-export/publication.json` y se informan en la entrega.
Este documento, preparado antes del commit, no atribuye un resultado remoto futuro.
