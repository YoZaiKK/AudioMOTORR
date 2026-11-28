# Etapas 18.1–18.4 — Importación MIDI

Base local: `bc2fc169c59977fa4cb95948afd9520858a74793`, árbol limpio.
El usuario autorizó implementar las cuatro fases propuestas, hacer commit y push.
El [plan](plan-etapa-18.md), [contrato](../docs/midi-import-contract.md) y
[guía](../howToRunThis/17-importacion-midi.md) fijan el alcance.

| Fase | Implementación y resultado                                                                                                                                                           |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 18.1 | Contrato, modelos de preview/partes/notas/selección y políticas explícitas de capacidad, tempo y pérdidas.                                                                           |
| 18.2 | Parser SMF0/1 PPQN acotado, running status, matching de notas y conversión independiente de extremos; fixtures originales y seis contratos de aplicación.                            |
| 18.3 | Preview inmutable con receipt, importación atómica, CLI y dos comandos IPC con DTO/bindings/ACL; v6 y exportación sin depender del MIDI original.                                    |
| 18.4 | Panel de archivo/análisis/selección/gráficos/aceptación, gates UI/backend, pruebas, GUI real, capturas y ZIP extraído. Commit/push forman la entrega; CI se vincula a su SHA exacto. |

## Comportamiento y límites

Cada parte es un par pista/canal con notas. La selección de 1..4 IDs únicos se
convierte en filas del piano en el orden elegido. Cada parte debe caber en
64 notas, tonos 24–84 y 64 compases. Se preservan silencios de entrada/salida
hasta el end-of-track de las partes elegidas. Los extremos se redondean a
96 ticks/negra; cero duración, capacidad excedida o partes incompatibles bloquean
su selección. Tempo fijo 20..300 BPM y compás 4/4; los cambios no se aplanan.

Mensajes de interpretación descartados y ajustes de tiempo requieren aceptación
explícita. El instrumento sigue siendo senoide, con el mezclador y las 16 voces
existentes. Preview no cambia el proyecto. Aplicar usa el contenido analizado
aunque el archivo cambie, consume el receipt y requiere audio cerrado/preparación
liberada. Reemplaza piano/tempo/modo y reinicia bucle/automatización; conserva
título/path/mixer y otros documentos. No guarda ni inicia reproducción.

La lectura está limitada a 1 MiB, 64 tracks, 65536 eventos y 8192 notas; valida
chunks, VLQ, status, límites y end-of-track antes de convertir. Matching ambiguo,
notas sin pareja y corrupción rechazan el archivo. Fallos de selección, receipt,
estado o parseo dejan el proyecto intacto. El esquema JSON sigue en v6. Se promueve
serde_json, ya presente, de dependencia de tests a runtime CLI; lockfiles intactos,
sin nuevos paquetes ni dependencias MIDI. El motor/render y esquema no cambian.

## Pruebas y bloqueo local de un ejecutable

- **99 pruebas frontend correctas**, incluidas selección/orden/capacidad,
  pérdidas, partes bloqueadas, respuestas tardías y gates de browser/audio/preparación.
- **Ocho contratos MIDI release correctos:** seis app y dos CLI. Abarcan formatos
  0/1, partes/canales, running status, velocity cero, redondeo, límites exactos,
  todas las truncaciones del fixture, tempo/compás incompatibles, receipts,
  atomicidad/Busy, contenido fijado, v6 trasladado y exports equivalentes.
- **Contrato IPC MIDI correcto**, con receipt decimal, requests estrictos,
  rechazo sin mutación, Busy, aplicación, consumo del receipt y guardado v6.
  La pasada workspace también ejecutó el contrato junto a los existentes.
- Tipos, bindings, lint, formato/build frontend, walkthrough CLI, contratos
  headless/workspace/IPC, adaptador nativo y Clippy correctos hasta el punto de
  interrupción del check. La continuación explícita pasó los 36 unitarios de
  diagnóstico, contratos de memoria offline/sample-loading y Clippy final.
- **Nueve contratos de diagnóstico release correctos**, incluido el gate de
  help/features y los diagnósticos de navegación/automatización anteriores.
  La CLI RT release final se compiló y su ejecutable congelado pasó smoke MIDI.
- Ambas tareas CI incorporan el comando reproducible
  `cargo test -p daw-app -p daw-cli --release --locked --test midi_contract`.

`npm run check` **no terminó verde en esta máquina**: la segunda pasada
(2026-11-28 01:15:41–01:20:15 UTC) se detuvo al iniciar el ejecutable debug
`offline-diagnostics`, en el gate CLI existente. Windows devolvió error 32
(archivo en uso) y después error 5 (acceso denegado). Se reprodujo fuera del
sandbox y en un target limpio. La CLI normal, la release instrumentada, los tests
y la GUI sí ejecutan. No se omitió ni cambió el gate para ocultar el fallo.
Las comprobaciones posteriores se ejecutaron explícitamente y pasaron; CI hosted
debe comprobar el check completo en la revisión publicada.

La consulta de seguridad no dio una detección de Defender que identificara la
causa; se observó Kaspersky instalado y se pidió información de una posible
alerta al usuario. No se cambiaron protecciones ni exclusiones. Se conservan
las pasadas fallidas. La primera detectó imports Node faltantes en el generador;
fueron corregidos. Antes se corrigieron dos errores de tests nuevos (tamaño de
render manual y conversión de error) y se habilitó serde_json en runtime CLI.

## Aceptación desktop real y exportación

Tauri/WebView2 compilado verificó rechazo de archivo truncado y preview con
tempo variable bloqueado sin modificar un proyecto v6 con curvas/bucle activos.
Seleccionó cuatro partes en orden **3,0,1,2**, mostró sus notas y aplicó el
contenido original aunque el archivo analizado se reemplazó después. Se
comprobaron las 12 notas exactas, mixer conservado y resets de bucle/curvas.
Guardó v6, trasladó la carpeta a una ruta con espacios y reabrió sin MIDI válido.

Se comprobó aceptación de pérdidas para el ejemplo de running status/redondeo
y bloqueo de importación con audio activo. Salida inventariada en la propia GUI:
**Speakers (2- Realtek(R) Audio)**, WASAPI **48000 Hz estéreo f32**,
`wasapi:{0.0.0.00000000}.{7ca1b2e0-ec85-4d31-bc07-f036d5ce34a3}`.
El piano importado produjo señal observada, inició **12 notas**, completó la
canción sin rechazos por voces y pasó Stop/cierre normal. Es prueba funcional
debug, sin inferir tiempos RT, continuidad acústica o escucha del usuario.

Capturas reales a **1000/360**, revisadas visualmente, panel completo y sin
overflow horizontal: [metadatos](../docs/screenshots/stage18-midi.json),
[1000](../docs/screenshots/stage18-midi-1000.png),
[360](../docs/screenshots/stage18-midi-360.png).
Sin excepciones JS; preview/export/audio dejan limpio el proyecto guardado.

UI/IPC en bloques 256/127/4096 y CLI extraída 127/4096 producen bytes idénticos:
**96000 frames**, 48 kHz estéreo float32, pico **0.19051820039749146**,
SHA-256 `815ce83dfe5a3a4e324a96eeb16cf02b03b7c9212b3845c66abbc1042af4ee0f`.
La duración de una pasada conserva el silencio final del track. Se incluyen
un [MIDI original sintético](../docs/examples/midi-four-parts.mid) y el
[proyecto v6 importado](../docs/examples/imported-midi.json).

## Paquete portable y trazabilidad

`target/stage18/AudioMOTORR-midi-preview-win-x64.zip`, **6051769 bytes**,
SHA-256 `f77fa19b38a330362cfde5e5e3b51fd42e3bb4db71a252a5df51ec06935b192b`.
GUI debug incorporada, CLI RT release congelada, proyecto importado, cuatro
MIDI originales (válido, redondeado, tempo variable y truncado), imágenes,
protocolo, instrucciones, métricas de aceptación y SHA256SUMS.
**14 archivos verificados** tras extraer en una ruta con espacios.
La CLI importa por su cuenta las mismas notas/tempo/modo que la GUI, comprueba
aceptación y rechazos y exporta el mismo PCM. La GUI extraída abre el proyecto
e inspecciona el MIDI incluido, sin inicializar audio, y cierra normalmente.
Requiere WebView2; ZIP preview local, sin instalador ni publicación de binarios.

El [manifiesto](evidencia-midi-18.json) fija hashes de fuentes/configuración,
binarios, pruebas, fixtures, capturas, exports y paquete. Los manifiestos
anteriores permanecen históricos. La evidencia se captura **antes del commit**:
su revisión de entrega es el commit que la contiene. El push y la CI posteriores
se verifican sobre ese SHA y se registran en `target/stage18` y en el mensaje
de entrega, sin atribuirles resultados anticipados en este manifiesto.

## Alcance siguiente

Las cuatro fases tienen implementación y aceptación local dentro del contrato.
Grabación, puertos MIDI, exportación SMF, mapas de tempo/compás y plugins siguen
pendientes de un hito posterior. Los pendientes históricos de escucha se
conservan; esta aceptación funcional no los cierra.
