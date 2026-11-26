# Etapas 15.1–15.4 — Piano roll e instrumento polifónico

Fecha: 2026-11-25 (México). Base: `29df030`, árbol limpio al iniciar. El usuario
solicitó las cuatro etapas de desarrollo siguientes. Se implementan contrato,
dominio, motor y editor/integración. Los pendientes históricos de escucha/CI de
13/14 se conservan por separado; no se interpretó aprobación general como escucha.

| Entrega | Resultado                                                                                                                 |
| ------- | ------------------------------------------------------------------------------------------------------------------------- |
| 15.1    | Contrato explícito de tiempo/tono/velocidad/duración/solapamientos, instrumento y compatibilidad.                         |
| 15.2    | Cuatro pistas × 64 notas, 96 ticks por pulso, 1–64 compases, identidades estables y edición atómica.                      |
| 15.3    | Senoide polifónica de 16 voces, eventos exactos, attack/release, mixer, transporte, observación y memoria instrumentada.  |
| 15.4    | Sesiones manual/nativa, JSON v4 y migraciones v1/v2/v3, exportación, IPC/ACL, editor visual y observación real del motor. |

## Decisiones

El piano roll es una canción independiente seleccionada mediante modo `pianoRoll`.
El instrumento de senoide permite tono/duración reales sin modificar el sampler
one-shot ni añadir resampling, MIDI externo o plugins. Las notas no se insertan
todavía dentro de clips/regiones; los modos previos conservan sus documentos.
Pistas se conectan directamente a los cuatro canales del mixer. El sonido no
pretende imitar un piano acústico. [Contrato](../docs/piano-roll-contract.md) y
[guía](../howToRunThis/14-piano-roll.md).

El dueño de control valida/precalcula/ordena antes de instalar el motor. Render
mantiene memoria y voces acotadas y no toca archivos/IPC. La UI observa el reloj
exacto, no programa notas con temporizadores. Las ediciones requieren audio
cerrado y la inicialización requiere un clic, sin Play implícito.

## Verificación local

- `npm run check`: correcto, 20:14:48–20:18:06 UTC del 25 de noviembre.
  Incluye bindings, TypeScript/lint/formato/build, CLI, regresiones headless/
  workspace/adaptador nativo, gates de features, memoria y clippy.
- **81 pruebas frontend** correctas, incluidas tres nuevas del piano roll y
  una del cliente IPC. Se repitieron tras el ajuste del mensaje inicial y la
  regla de compases fija; lint y TypeScript/build finales correctos.
- Contratos nuevos: dos de dominio, cuatro del motor, cuatro de proyectos/
  aplicación, uno IPC integrado y uno de memoria instrumentada.
- **Release: ocho pruebas de motor/proyectos y una de memoria correctas.**
  La referencia independiente verifica senoide/envolventes/timing y tres octavas;
  bloques 1/127/4096, BPM 20/127.25/300, mono/estéreo, voz rechazada por pool,
  pausa/tempo/Stop/reinicio y aliasing rechazado. Memoria de procesamiento:
  cero asignaciones/liberaciones/bytes; el dueño libera el único Box después.
- Proyecto: v4 estricto/round-trip, migración v1/v2/v3, arreglo v3 no vacío
  conservado, errores sin mutación, traslado, silencio y colas exactas. El
  contrato IPC usa la aplicación real con runtime Tauri mock y sesión manual.
- `npm run desktop:build -- --debug --no-bundle`: correcto, frontend empaquetado.
  Se ejecutó después de las pruebas Rust; no depende de un servidor Vite.

WebView2 real: apertura de v3 sin reescribirlo, modo Piano roll, siete notas en
cuatro pistas, crear/eliminar/recrear/mover/redimensionar, v4 guardado, traslado,
reapertura y exportación desde UI. La regla de compases queda visible al
desplazar verticalmente las notas. Capturas reales a 1000 y 360 píxeles, con el
panel completo y sin desbordamiento horizontal de la página. La app cerró
normalmente; el audio permaneció sin inicializar durante este flujo.

Las exportaciones UI/IPC con bloques 256/127/4096 son idénticas byte a byte:
**181061 frames musicales + 240 de cola = 181301**, 48 kHz estéreo float32,
siete notas iniciadas, sin pool lleno; pico 0.14763369. SHA-256 del WAV:
`82a6c9942639c63496cf37b3cf101b3aaebd86ff4e0e0fd2d9bcdf42f813c4cc`.

[Captura y metadatos](../docs/screenshots/stage15-piano.json),
[ejemplo portable sin WAV](../docs/examples/piano-roll.json) y
[manifiesto de fuentes/checks](evidencia-piano-15.1-15.4.json).
Logs y binario de ejecución: `target/stage15`. Los cambios UI posteriores al
check global fueron verificados de nuevo con frontend/lint/TypeScript/build y
captura; el kernel y los contratos Rust/release conservan sus fuentes.
La ayuda CLI se actualizó después para describir v4 y la duración del piano;
se recompiló ese binario y se verificaron `--help`, `project-check` y dos
exportaciones del ejemplo contra la GUI. Este cambio es solo texto de ayuda.

No se afirma medición física ni escucha del nuevo instrumento con resultados
anteriores de arreglo/launcher. El manifiesto histórico de 14 permanece intacto.
No hay dependencias nuevas ni cambios en lockfiles.

## Continuidad de 15.5

Los diagnósticos y la matriz física del piano ya se ejecutaron y tienen entrega
local verificada en el [reporte 15.5/16](etapas-15.5-16.3.md). Los resultados
inferiores conservan el alcance de la captura original; escucha y CI continúan
pendientes por separado. La automatización 16.1–16.3 está implementada.

## Siguiente entrega al finalizar este incremento histórico

15.5: aceptación ampliada, diagnósticos propios del piano roll, matriz física,
observación de escucha y entrega/CI del SHA correspondiente. Las pruebas locales
de integración necesarias para 15.4 no sustituyen ese cierre. Después sigue
automatización. No se hace commit/push en esta implementación salvo solicitud.
