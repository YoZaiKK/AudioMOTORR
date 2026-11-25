# Etapas 14.3.b, 14.3.c, 14.3.d y 14.4 — Arreglo completo

Fecha: 2026-11-18 (México). Base: `f9158b1`, árbol limpio al iniciar. El usuario
pidió implementar las cuatro entregas siguientes del plan. Se ejecutan proyecto/
exportación, editor desktop, aceptación integrada y diagnósticos propios del arreglo.

## Entregas implementadas

| Entrega | Resultado                                                                                                                                                                                                |
| ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 14.3.b  | Project contiene arreglo y modo explícito; JSON v3 estricto, lectura/migración v1/v2, referencias protegidas y exportación del arreglo completo con cut/finish.                                          |
| 14.3.c  | Editor de cuatro pistas: crear/mover/redimensionar/eliminar, límites/solapamiento, IPC/ACL y observación exacta de fase/final; ninguna nota se programa en UI.                                           |
| 14.3.d  | Aceptada localmente: WAV/IPC, guardado/traslado/reapertura, sesión manual, referencia PCM independiente, 77 frontend, check/build y capturas WebView2 reales con exportaciones idénticas.                |
| 14.4    | Diagnósticos implementados y medidos: 72 casos offline, seis casos nativos y seis reaperturas; paquete preview local extraído/verificado. Cierre formal pendiente de escucha humana y CI de la revisión. |

## Decisiones y compatibilidad

JSON v3 conserva una matriz 4 × 32 de regiones opcionales, cada una con clip,
inicio y longitud. V1/v2 conservan modo y valores exactos, con arreglo vacío;
no se reescriben al abrir. No se acepta un modo Arrangement ni campos nuevos
ocultos bajo v2. La carga valida el grafo completo antes de reemplazar selección;
el guardado valida referencias antes de crear/copiar recursos.

Las ediciones de clips verifican las referencias del arreglo además de escenas.
Edición de regiones y cambio de modo requieren audio cerrado. La inicialización
del proyecto captura su arreglo actual y no implica Play. La copia instalada
sigue separada del documento y de la observación de audio.

La exportación usa el mismo motor. En modo Arreglo el número de compases procede
del último fin de región; `bars` se mantiene en uno como valor de API y otros
valores se rechazan. Cut emite solo los frames musicales. Finish consume las
notas anteriores al fin que coincidan en su mismo frame y luego las colas exactas;
un final silencioso no añade un frame vacío. Patrones/escenas mantienen su semántica.

El DTO transmite u64/u128 como cadenas decimales. La UI usa snapshots observados,
descarta sesiones cerradas/fallidas y limita las coordenadas al horizonte musical.
Las capturas anteriores del launcher se conservan como evidencia histórica.

## Verificación

Pruebas focales de proyecto/exportación y regresiones v1/v2 correctas; oráculo
independiente a 1/7/800 Hz, mono/estéreo, BPM 20/127.25/300, cut/finish y bloques
1/127/4096. Aceptación IPC correcta con WAV reales, archivos trasladados y
exportación sin alterar la sesión o el documento. Frontend: **77 pruebas correctas**.
El diagnóstico de arreglo pasa sus referencias, memoria y lifecycle manual.

- `npm run check`: correcto, ejecución final 23:17:38–23:20:13 UTC del 18 de noviembre;
  formato/lint/TypeScript, frontend, contratos headless/workspace y bindings.
- `cargo test -p daw-app --release --locked --test arrangement_project_contract --test project_v2_contract`:
  nueve pruebas correctas.
- `cargo test -p daw-cli --release --features offline-diagnostics --locked --bin daw-cli`:
  24 pruebas correctas. Clippy workspace/all-targets con `-D warnings`: correcto.
- `npm run desktop:build -- --debug --no-bundle`: correcto después del check final;
  frontend empaquetado, sin servidor de desarrollo.
- WebView2 real: creación/movimiento/redimensión, JSON v3 portable, traslado,
  reapertura, preparación y exportación completa de seis compases a 48 kHz estéreo
  float32. Bloques 256/4096 idénticos: **543183 frames musicales + 102 de cola**,
  50 notas iniciadas, sin faltantes ni pool lleno. La app cerró normalmente;
  audio sin inicializar durante esta captura. Ver [captura y metadatos](../docs/screenshots/stage14-arrangement.json).

La revisión visual detectó que el formulario no cargaba inicialmente la longitud
de la región seleccionada. Se corrigió y se añadió una regresión; el check final
y la segunda captura verifican el valor guardado. También se bloquea la
inicialización del secuenciador desde el sampler cuando el modo es Arreglo.
Estos ajustes UI son posteriores a la medición física: las fuentes Rust/Cargo y
el binario CLI medido conservan sus hashes. La GUI fue reconstruida después.

Se adaptaron las expectativas de formato de los tests antiguos a v3 y se
conservaron casos explícitos de migración v1/v2, campos duplicados y versiones
desconocidas. No se agregan dependencias ni paquetes externos.

## Mediciones de 14.4

Dos ejecuciones `arrangement-bench --channels 1|2`: **72 casos** a 48 kHz,
bloques 1/127/256/4096, Empty/Beat/Dense y BPM 95.5/127.25/300. Todos pasan
oráculo independiente PCM/eventos/fase/fin/voces y cero memoria durante
procesamiento; cada dueño libera sus cuatro buffers fuera del procesamiento.
La carga offline, especialmente con bloques de un frame, no mide el plazo de
un callback nativo. No se reemplaza el máximo registrado por percentiles.

Matriz física: fuentes mono/estéreo × Empty a 95.5, Beat a 127.25 y Dense a 300 BPM;
cada caso abre una sesión y luego otra nueva, con preparación independiente.
Salida **WASAPI, 48000 Hz, estéreo f32** en **Speakers (2- Realtek(R) Audio)**,
ID explícito `wasapi:{0.0.0.00000000}.{7ca1b2e0-ec85-4d31-bc07-f036d5ce34a3}`.
Host Windows 11 Pro 10.0.26200 x64, i7-1185G7; controlador Realtek Audio
6.0.9954.2 del 2026-02-11. El manifiesto conserva driver/OS, argumentos, WAVs,
fuentes, binario y hashes de logs.

Las **12 sesiones** acumulan **6311 callbacks / 3036192 frames medidos**,
con bloques observados de 480–1056 frames. Máximo real de procesamiento:
**5.4103 ms / 54.103 % del presupuesto**; el mayor límite superior p99 por
histograma es 131071 ns. **Cero** asignaciones/liberaciones/bytes durante
procesamiento, muestras no finitas y plazos excedidos. Se conserva el pico de
5.4103 ms; no se repitió para sustituirlo por una ejecución más favorable.

El runner verifica Play, pausa/fase congelada, cambio de tempo pausado,
reanudación hasta final/colas, contadores independientes, Stop/silencio,
cierre y reapertura sin intención previa. Las métricas incluyen calentamiento
detenido y controles; el snapshot puede ir un callback detrás. No prueban
continuidad acústica ni escucha humana. Se solicitó observación de escucha
durante la matriz y no hay respuesta registrada: permanece pendiente.

## Paquete local y trazabilidad

Artefacto: `target/stage14-four-20261118/AudioMOTORR-arrangement-preview-win-x64.zip`,
**5678904 bytes**, SHA-256
`4614948ec70e2707fcdf4b6ce94092c11aa07550121a85e27c5ce2829c8a77e4`.
Incluye GUI debug empaquetada, CLI release instrumentada, ejemplo v3 de seis
compases con cuatro WAV relativos, capturas, instrucciones y `SHA256SUMS`.
Es una vista previa Windows x64 con WebView2 requerido, no un instalador ni
una publicación remota.

Extraído en `target/stage14-four-20261118/package extracted`: 12 archivos
verificados, `project-check` correcto y exportaciones CLI con bloques 127/4096
idénticas a la exportación GUI. No se abrió audio para esta comprobación.
SHA-256 del WAV común:
`d18c20aa91492169dcaf7924adc56681daaba7f7f0f0856552b559a5772bebbe`.

[Manifiesto de evidencia](evidencia-arreglo-14.3b-14.4.json): base Git, huella de
fuentes/configuración/pruebas, checks, logs, mediciones, capturas y ZIP. Los
artefactos/logs de ejecución se conservan en `target/stage14-four-20261118`;
las imágenes y el manifiesto están en el árbol fuente. No se atribuye una CI
histórica a esta revisión. Durante la implementación del 18 de noviembre no
se hizo commit ni push; la entrega local posterior se registra a continuación.

## Entrega local solicitada — 2026-11-25

El usuario solicitó el commit de las cuatro entregas y el desglose siguiente.
Se agrupan código, contratos/pruebas, bindings/ACL, guías, capturas, README y
evidencia. Verificación previa: las 206 fuentes/configuraciones/pruebas coinciden
con el manifiesto, igual que capturas, logs y ZIP; el código conserva los checks
correctos de la ejecución anterior. Solo se actualiza documentación en esta
operación y se comprueban de nuevo formato, enlaces locales y diff.

El commit local no publica una revisión ni confirma escucha; CI/escucha siguen
pendientes. El manifiesto conserva sus valores históricos de captura, incluyendo
el estado sin commit de entonces. El [plan actualizado](plan-etapa-14.md#siguientes-pasos--actualización-2026-11-25)
separa publicación/CI y observación de escucha del siguiente producto: contrato,
dominio, motor, integración/editor y aceptación del piano roll; automatización después.

## Límites y entrega

La implementación de las cuatro entregas no confirma escucha ni CI remota.
No se atribuyen métricas del launcher a este nuevo camino. Tampoco se afirma
loopback acústico, latencia extremo a extremo, unplug/estrés prolongado o soporte
físico de Linux/macOS. El cierre formal de 13 conserva su escucha pendiente.
La etapa 14 conserva pendientes separados de escucha y CI del SHA entregado;
implementación, aceptación y entrega local verificadas. Sigue cerrar esas
observaciones antes del cierre formal; piano roll/automatización son los
siguientes hitos de producto del roadmap. No se implementa piano roll, automatización, MIDI,
grabación, plugins, seeking, bucles ni mapas de tempo en este alcance.
