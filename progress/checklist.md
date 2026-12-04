# Etapas de implementación

**Plan posterior a 19–21, paso 1 verificado localmente.**

- [x] Confirmar apertura con cambios pendientes y conservar el documento ante fallos.
- [x] Verificar el guardado en la ruta correcta, el cierre con Escape y la devolución del foco en WebView2.
- [x] Reorganizar la ventana, conservar borradores y verificar los cuatro modos en Windows. [Resultados del paso 2](etapa-2-reorganizacion-ui.md).
- [x] Definir, implementar y verificar el primer flujo de regiones WAV. [Resultados del paso 3](etapa-3-regiones-wav.md).

**19–21 — Entradas y grabación entregadas en `99c92e2`:** monitor MIDI,
tomas revisables y captura WAV con preparación portable de samples.
[Reporte](etapas-19-21-entradas-grabacion.md), [contrato](../docs/recording-contract.md)
y [guía](../howToRunThis/19-entradas-y-grabacion.md). Hardware MIDI no disponible;
captura física de micrófono no ejecutada. No se declara cierre físico.
[CI Linux/Windows correcta](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/46209540935)
para ese SHA; [consolidación y cierre del alcance acordado](cierre-19-21.md).
La consolidación `71aad86` pasó Linux headless y Windows desktop en el
[run 46250351221](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/46250351221).
El [plan de trabajo posterior](plan-siguientes-pasos.md#plan-de-trabajo-tras-las-etapas-1921)
prioriza la protección de ediciones, la reorganización de la UI y luego las regiones de audio.

**Exportación MIDI del piano implementada y verificada localmente:** exportador
SMF1, CLI/IPC/panel, reimportación con pistas vacías y ZIP extraído comprobado.
[Reporte y entrega local](exportacion-midi.md), [manifiesto](evidencia-exportacion-midi.json).

**Actualización 2026-11-28:** 110 tests frontend, 16 pruebas MIDI release y check
completo correctos; GUI real, exportación con audio activo y 16 archivos del ZIP
extraído verificados. [Entrega de código](entrega-exportacion-midi.md).
La implementación de entrada MIDI (19), grabación MIDI (20) y captura de audio
(21) avanzó después por autorización del usuario, registrada arriba y en el
[plan vigente](plan-siguientes-pasos.md).

**18.1–18.4 — Importación de archivos MIDI:** [reporte](etapas-18.1-18.4.md), [plan](plan-etapa-18.md).
SMF 0/1 PPQN, selección de partes pista/canal, vista previa, importación atómica
y persistencia v6 con el instrumento existente. El reporte registra comprobaciones,
paquete y publicación. Los puertos y la grabación llegaron en 19–21. Los mapas de tempo siguen pendientes.

**17.5.a–d implementadas y verificadas localmente:** [diagnósticos y entrega de navegación](etapa-17.5-navegacion.md).
144 casos offline, 18 casos físicos y 18 reaperturas Realtek/WASAPI con piano/arreglo,
rangos fuera de rejilla y automatización activa. GUI/exports y ZIP extraído verificados;
gates release en CI Linux/Windows. Escucha explícita y CI publicada siguen pendientes.
En esa entrega se acordó importación MIDI 18.1–18.4, ya implementada y entregada.

**17.1–17.4 implementadas y verificadas localmente:** [posición y bucles](etapas-17.1-17.4.md).
Piano/arreglo, automatización alineada, proyecto v6/migración v1–v5, comandos
observados y editor. Check completo, 92 frontend, contratos release/memoria y
aceptación WebView2/native piano correctos. La verificación propia de 17.5 se registra arriba; la escucha histórica se conserva separada.

**16.4 verificada localmente:** [diagnósticos y aceptación de automatización](etapa-16.4-automatizacion.md).
72 casos offline y 18 sesiones Realtek/WASAPI con curvas activas correctos; GUI/exports
y ZIP extraído verificados. Gates release agregados a CI Linux/Windows. Cierre formal
pendiente de escucha explícita y CI del SHA publicado; siguiente hito de producto por definir.

**15.5 y 16.1–16.3:** [diagnósticos del piano y automatización](etapas-15.5-16.3.md).
Modelo/motor/editor de volumen y panorama, proyecto v5 y migraciones v1–v4 implementados.
Check/build y entrega local verificados: 72 casos offline, nueve casos físicos y nueve reaperturas del piano, GUI/CLI extraídas y curvas comprobadas. Escucha/CI separadas; sigue 16.4.

**15.1–15.4 implementadas localmente:** [piano roll, instrumento y proyecto v4](etapa-15-piano-roll.md).
Cuatro pistas de notas, edición visual, senoide polifónica, sesiones y exportación.
15.5 dispone de diagnósticos/medición/entrega local en el reporte nuevo; sigue **16.4** de automatización.
Los pendientes de escucha/CI de 13/14 se conservan separados.

**Estado vigente (2026-11-25 México):** [etapa 11 cerrada](cierre-etapa-11.md)
tras «Si se escucha». Persistencia y exportación de etapa 12 implementadas;
[corrección de precisión JSON](correccion-12-precision-json.md) verificada en
check completo, release (9 casos), build y WebView2 real. Corrección de precisión publicada en `4f126dc`. CI Linux/Windows del SHA exacto correcta en [run 43362943622](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/43362943622); etapa 12 cerrada dentro de su alcance.
[Continuidad](ejecucion-11.4b-12.md). **13.1 implementado localmente:**
[modelo y contrato de clips/escenas](etapa-13-modelo-clips-escenas.md).
**13.2 implementado localmente:** [transiciones y reproducción de clips](etapa-13-transiciones-motor.md).
**13.3.a implementado localmente:** [sesiones y comandos de clips](etapa-13-sesiones-clips.md).
**13.3.b implementado localmente:** [proyectos v2 y exportación de escenas](etapa-13-proyectos-escenas.md).
**13.3.c implementado localmente:** [coordinación de aplicación](etapa-13-aplicacion-clips.md).
**13.3.d implementado localmente:** [desktop de clips/escenas](etapa-13-desktop-clips.md).
**13.3.e aceptada localmente:** [integración de clips/escenas](cierre-integracion-clips-13.3e.md).
**13.4.a implementada localmente:** [diagnósticos de clips/protocolo nativo](etapa-13-diagnosticos-clips.md).
**13.4.b medida localmente:** [matriz nativa y reaperturas](etapa-13-medicion-nativa-clips.md); escucha pendiente.
**13.4.c entrega/CI verificadas:** [revisión ca37f74 y paquete local](etapa-13-entrega-ci.md), Linux/Windows correctas.
**14.1 implementada localmente:** [modelo de arreglo](etapa-14-modelo-arreglo.md).
**14.2 implementada localmente:** [reproducción del arreglo en el motor](etapa-14-arreglo-motor.md).
[Entrega conjunta de 14.1–14.2](entrega-arreglo-14.1-14.2.md): código, pruebas,
documentación y evidencia incluidos en el commit local solicitado.
**14.3.a implementada localmente:** [sesiones y aplicación de arreglos](etapa-14-sesiones-aplicacion.md).
**14.3.b–d y diagnósticos 14.4 implementados:** [proyecto, editor, aceptación y diagnósticos](etapas-14-proyecto-editor-diagnosticos.md).
Check/build y aceptación WebView2 correctos; 72 casos offline, seis casos nativos y seis reaperturas medidos. Paquete local extraído/verificado; escucha y CI del SHA pendientes, según el [plan](plan-etapa-14.md). La escucha de 13.4.b y el cierre formal
de 13 siguen pendientes; se continúa el desarrollo por indicación del usuario.

## Etapa 18 — Importación MIDI

- [x] 18.1: contrato y modelos de preview/selección acotados.
- [x] 18.2: parser SMF0/1, PPQN/running status, notas y conversiones verificadas.
- [x] 18.3: importación atómica, CLI/IPC, v6, reproducción y exportación.
- [x] 18.4: panel, preview, selección, gates, GUI/ZIP reales y documentación.
- Publicación: commit/push autorizados; el reporte distingue evidencia anterior al commit de CI del SHA publicado.

## Etapa 17 — Posición y bucles

- [x] 17.1: contrato y modelo acotado de loop y destino.
- [x] 17.2: motor piano/arreglo, fades, overshoot exacto y automatización alineada.
- [x] 17.3: sesiones, recibos/resultados, v6 y migraciones v1–v5.
- [x] 17.4: editor/validaciones, aceptación IPC/GUI, release/memoria y capturas.
- [x] 17.5.a: benchmark/oracle y runner nativo dedicados, contratos release.
- [x] 17.5.b: 144 casos offline, 18 casos físicos y 18 reaperturas identificadas.
- [x] 17.5.c: GUI/exports y paquete portable extraído con GUI/CLI verificados.
- [x] 17.5.d: evidencia, documentación, gates CI y revisión local de entrega.
- [ ] Cierre formal: escucha explícita y CI Linux/Windows del SHA publicado.

## Etapa 16 — Automatización

- [x] 16.1: contrato y modelo fijo de puntos/curvas.
- [x] 16.2: evaluación por frame, reloj/transporte y mezcla.
- [x] 16.3: proyectos v5/migraciones, exportación, IPC/ACL y editor observado.
- [x] 16.4.a: benchmark/runner y contratos debug/release propios.
- [x] 16.4.b: 72 casos offline y nueve casos/nueve reaperturas físicas con curvas activas.
- [x] 16.4.c: GUI, migración/exportaciones, capturas y paquete extraído con GUI/CLI comprobados.
- [x] 16.4.d: evidencia/documentación, gates CI y revisión local de entrega.
- [ ] Cierre formal 16.4: escucha explícita y CI del SHA publicado.

## Etapa 15 — Piano roll

- [x] 15.1: contrato de notas, tiempo, instrumento y compatibilidad.
- [x] 15.2: modelo acotado, identidades y edición atómica.
- [x] 15.3: instrumento/scheduler, mixer, transporte y referencias PCM/memoria.
- [x] 15.4: sesiones, v4/migraciones, exportación, IPC/ACL y editor visual.
- [x] 15.5: benchmark y runner nativo propios con referencias/memoria y pruebas manuales.
- [x] 15.5: 72 casos offline, nueve casos físicos y nueve reaperturas con memoria/plazos correctos.
- [x] 15.5: ZIP extraído, GUI empaquetada y ejemplos/exportaciones CLI verificados.
- [ ] 15.5: confirmación explícita de escucha y CI de la revisión para cierre formal.

## Etapa 14 — Arreglo en línea de tiempo

- [x] 14.1: contrato y modelo independiente, regiones acotadas, validación y snapshots.
- [x] 14.2: motor determinista, transporte, referencias PCM/eventos y memoria.
- [x] 14.3.a: sesiones y aplicación.
- [x] 14.3.b: persistencia v3, migraciones v1/v2 y exportación de arreglo.
- [x] 14.3.c–d: editor desktop, aceptación IPC/WAV, 77 frontend, check/build y capturas WebView2 reales.
- [x] 14.4: diagnósticos propios del arreglo con referencias/memoria y runner nativo.
- [x] 14.4: 72 casos offline, seis casos físicos y seis reaperturas Realtek/WASAPI, memoria/plazos correctos.
- [x] 14.4: paquete preview local con proyecto portable, hashes y exportación verificados tras extraer.
- [ ] 14.4: observación explícita de escucha del arreglo.
- [x] 14.4: entrega de código, pruebas, documentación y evidencia en el commit local solicitado el 2026-11-25.
- [ ] 14.4: publicación y CI del SHA exacto; cierre formal tras escucha/CI.

Piano roll 15.1–15.5 y automatización 16.1–16.3 implementados dentro del alcance
local descrito arriba. [16.4: diagnósticos, matriz nativa, aceptación y entrega](plan-siguientes-pasos.md#próxima-entrega-164--verificación-y-cierre-de-automatización).
La verificación local de 16.4 está completada; su cierre de escucha/CI se registra por separado.

Fuente de requisitos: [documento original](rust-daw-bootstrap-prompt.md).
Registro de decisiones, comandos y limitaciones: [detalles](detalles.md).

Estado actual (2026-11-12): etapas 1–10 completadas dentro de su alcance;
11.1 y 11.2 implementados localmente; ver [modelo de patrón](etapa-11-modelo-patron.md)
y [planificador](etapa-11-planificador.md). 11.3.a implementado localmente:
[servicio secuenciado](etapa-11-sesiones-secuenciador.md). 11.3.b implementado localmente:
[aplicación](etapa-11-aplicacion-secuenciador.md). 11.3.c implementado localmente:
[desktop](etapa-11-desktop-secuenciador.md). 11.3.d aceptada localmente:
[referencia e integración](cierre-integracion-secuenciador-11.3d.md).
11.4.a implementada localmente: [diagnósticos y protocolo](etapa-11-diagnosticos-secuenciador.md).
11.4.b: matriz física medida, escucha confirmada; [cierre](cierre-etapa-11.md). Etapa 12 implementada localmente:
[persistencia/exportación](etapa-12-persistencia-exportacion.md). Entrega/CI correctas;
siguen clips/escenas 13; etapa 11 cerrada tras la repetición confirmada.
Actualización de entrega: [12 cerrada](cierre-etapa-12.md), implementación `6c8c52e`
y CI Linux/Windows correcta; [publicación](publicacion-secuenciador-proyectos-11-12.md).
ver [cierre del sampler](cierre-etapa-9.md). Etapa 8 publicada en 1e6bca8,
con mediciones release sobre Realtek y CI Linux/Windows correcta en run 42524752652.
Ver [reporte de etapa 8](etapa-8.md) para checks, build, smoke y límites. Etapa 7 está
publicada en c6cf627 con CI Ubuntu/Windows correcta; [cierre](cierre-etapa-7.md).
Historial de etapa 9: 9.1–9.2 completadas; implementación 7acc1db con ambos jobs CI
correctos en run 42530699397. Se dispone de PCM/fixtures, banco fijo y voces raw;
preparación cerrada en 9.3 y sesiones manual/CPAL en 9.4.b verificadas sin hardware;
app/IPC/UI implementados en 9.4.c con mocks; integración auditada localmente en
9.4.d. Mediciones físicas correctas en 9.5.b; audibilidad confirmada por el usuario
tras la última repetición con audífonos.
Ver [reporte del kernel](etapa-9-voces.md).
9.3.a fija el contrato; 9.3.b implementa lectura/decodificación de recursos
individuales; 9.3.c implementa banco completo/permisos/presupuesto agregado.
9.3.d verifica fallos/cancelación/cierre y propiedad entre hilos.
9.3.e verifica fixtures WAV → banco → Sampler offline y matriz de aceptación.
9.3.f cierra preparación localmente. 9.4.a integra sampler en AudioEngine con
transporte/headroom/rampas, verificado offline. 9.4.b conecta sesiones/outcomes
en audio. 9.4.c conecta Application/DTO/IPC/UI con mocks; 9.4.d audita/cierra
integración local y corrige recuperación/polling. 9.5.a implementa diagnósticos
sampler y benchmark offline sin CPAL. Seis mediciones 9.5.b correctas;
escucha confirmada. Auditoría de código/evidencia y CI de `4dc2c6c` correctas;
ver [auditoría 9.5.c](auditoria-cierre-9.5c.md) y cierre final de etapa 9.
Ver [reporte actual](etapa-9-diagnosticos-sampler.md).
Contrato 10.1, núcleo 10.2 y servicio 10.3.a implementados localmente;
coordinación de aplicación 10.3.b también implementada localmente; desktop 10.3.c implementado localmente; aceptación 10.3.d completada; diagnósticos 10.4.a listos; matriz nativa 10.4.b medida; CI propia y escucha confirmada; [etapa 10 cerrada](cierre-etapa-10.md). Las etapas 11–13
siguen sin implementación completa. Los apartados anteriores conservan el
historial de cada incremento; el cierre enlazado arriba registra el estado actual.
Plan vigente: [etapas 7–13](plan-etapas-7-13.md).
Registro actual: [continuidad del proyecto](continuidad-etapa-6.md).
Auditoría de objetivos, evidencia y plan detallado de 9.3:
[estado y siguiente etapa](estado-y-siguiente-etapa.md).
Git identifica las revisiones publicadas; consultar [Actions](https://github.com/YoZaiKK/AudioMOTORR/actions/workflows/ci.yml)
para el resultado remoto. CI creada y validada localmente no implica CI remota satisfactoria.

Las etapas 1–6 corresponden al fundamento original; las 7–13 continúan con los
siete hitos musicales en el orden acordado. No equivalen a las once secciones
del documento original. Una casilla se marca únicamente cuando existe
implementación o evidencia de la verificación indicada. Planificar no equivale
a implementar ni cerrar una etapa.

## Etapa 1 — Preparar el proyecto

- [x] Etapa terminada y compilada en Windows (2026-11-05).
- [x] Inspeccionar el repositorio y conservar el documento original.
- [x] Renombrar `prompt/` a `progress/` y crear el seguimiento.
- [x] Consultar y fijar versiones estables compatibles de Rust y frontend.
- [x] Configurar React + TypeScript + Vite en la raíz.
- [x] Inicializar Tauri 2 en `src-tauri/`.
- [x] Crear el workspace Cargo virtual con edition 2024 y resolver 3.
- [x] Generar un único lockfile de npm y uno de Cargo en la raíz.
- [x] Añadir comandos de desarrollo, build, formato, lint y diagnóstico.
- [x] Verificar instalación reproducible y compilación inicial.
- [x] Actualizar README y registrar resultados y limitaciones.

## Etapa 2 — Construir el motor

- [x] Etapa terminada y verificada en Windows (2026-11-05).
- [x] Crear `daw-domain` con documento mínimo, IDs y tipos validados.
- [x] Crear `daw-engine` con configuración y render de silencio.
- [x] Separar contador del dispositivo y posición musical.
- [x] Implementar Play, Pause, Stop y validación de BPM.
- [x] Comprobar comportamiento con diferentes particiones de bloques.

## Etapa 3 — Conectar el audio

- [x] Etapa terminada y verificada en Windows con audio real (2026-11-06).
- [x] Crear `daw-audio` con backend manual determinista.
- [x] Implementar CPAL opcional mediante `native-audio`.
- [x] Resolver dispositivos, canales y formatos negociados.
- [x] Implementar hilo de control y colas SPSC acotadas.
- [x] Distinguir comandos aceptados y aplicados, y publicar snapshots.
- [x] Implementar errores, inicialización, cierre y reinicio.
- [x] Integrar los casos de uso en `daw-app` y crear la CLI `smoke`.

## Etapa 4 — Conectar la interfaz

Estado: completada y verificada (2026-11-06), incluido smoke real de ventana y audio.

- [x] Etapa terminada y verificada en Windows (2026-11-06).
- [x] Crear comandos IPC y errores estructurados.
- [x] Generar DTO TypeScript desde Rust y centralizar `invoke`/`listen`.
- [x] Crear panel de audio, transporte, BPM y estado técnico.
- [x] Reflejar estado aplicado con eventos de hasta 15 Hz.
- [x] Limpiar suscripciones y tareas; contemplar StrictMode y cierre.
- [x] Verificar capabilities, CSP y modo navegador sin funciones nativas.

## Etapa 5 — Verificar el funcionamiento

- [x] Etapa terminada y verificada en Windows (2026-11-06).
- [x] Completar pruebas de contratos del motor, colas y lifecycle.
- [x] Verificar errores de inicialización desde React.
- [x] Ejecutar comprobaciones frontend y Rust, con y sin audio nativo.
- [x] Ejecutar CLI `smoke` con varios tamaños de bloque.
- [x] Comprobar regeneración de bindings y lockfiles.
- [x] Compilar desktop y registrar smoke real de ventana/audio si está disponible.
- [x] Crear howToRunThis en español con escenarios ejecutables y siete capturas reales.

## Etapa 6 — Documentar y automatizar

- [x] Etapa terminada localmente (2026-11-06); ver [cierre y evidencia](cierre-etapa-6.md).
- [x] Completar documentación de arquitectura, tiempo real y decisiones.
- [x] Completar instrucciones de Windows y limitaciones de otras plataformas.
- [x] Crear CI headless Linux y frontend/desktop Windows; validar con actionlint.
- [x] Documentar pruebas que requieren hardware y conservar evidencia anterior.
- [x] Registrar roadmap posterior: oscilador offline/WAV, nativo/rampas, sampler, mezcla, pasos, persistencia/exportación y clips.
- [x] Revisar los criterios finales contra el documento original.
- [x] Ejecutar check completo y después build Windows; comprobar lockfiles/bindings intactos.

Base CI 1ef9bd0 confirmada: Ubuntu headless y Windows desktop correctos.
Pendientes al cierre histórico de etapa 6: CI de cambios nuevos, Linux nativo/macOS,
desconexión física, otros formatos de hardware y mediciones de allocator/deadlines
y continuidad en release con señal. El estado actual de señal/mediciones está
en el [reporte de etapa 8](etapa-8.md).

## Plan posterior — definido el 2026-11-07

- [x] Definir etapas 7–13, responsabilidades, dependencias y aceptación.
- [x] Desglosar etapa 7 y fijar contrato propuesto de señal/transporte/WAV.
- [x] Enlazar plan, roadmap, README y continuidad sin anunciar funciones inexistentes.

## Etapa 7 — Oscilador offline y exportación WAV

Estado: completada el 2026-11-07; implementación c6cf627, CI remota correcta.
Detalle en [plan](plan-etapas-7-13.md) y [cierre](cierre-etapa-7.md).

- [x] 7.0: inspeccionar jobs de CI de 1ef9bd0; ambos success, evidencia en reporte.
- [x] 7.1: concretar API/políticas; hound 3.5.1 elegido y fijado en CLI durante 7.3.
- [x] 7.2: implementar oscilador opt-in en daw-engine con fase/transporte y pruebas.
- [x] Conservar modo de silencio por defecto y verificar particiones 1/127/256/4096.
- [x] 7.3: coordinar render acotado en daw-app y WAV float32 en CLI, sin hardware.
- [x] Cubrir duración exacta/cero, metadatos, muestras, destino existente y errores de I/O.
- [x] 7.4 local: cobertura WAV descubierta por check/CI, documentación real y checks/build correctos.
- [x] Confirmar CI remota de c6cf627: run 42419963899, ambos jobs success.
- [x] 7.5: registrar evidencia local/remota y cerrar la etapa según aceptación.

## Etapa 8 — Oscilador nativo, rampas y mediciones

- [x] Reutilizar oscilador por CPAL y exponer controles explícitos mediante aplicación/IPC/UI.
- [x] Probar rampas/transiciones y conservar lifecycle/errores.
- [x] Medir allocator, tiempos, carga y continuidad de muestras en release; registrar hardware y límites.
- [x] Registrar check completo, build Windows y smoke UI del incremento.
- [x] Registrar publicación/CI de 1e6bca8 por separado: run 42524752652, ambos jobs success.

No verificados: loopback acústico, unplug físico, estrés prolongado y plataformas
nativas Linux/macOS. La medición de muestras no prueba ausencia de dropouts.

## Etapa 9 — Sampler y voces

- [x] 9.1: fijar formato, límites, propiedad y política de 16 voces/agotamiento.
- [x] Implementar SampleBuffer inmutable, validación y compatibilidad de salida.
- [x] Añadir fixtures en memoria y cuatro pruebas de recursos (sin reproducción).
- [x] Registrar check completo, build Windows, formato/enlaces y hashes de 9.1.
- [x] 9.2: implementar banco fijo y kernel de voces con oráculos de muestras/particiones.
- [x] Implementar kernel raw con pool fijo y rechazo del nuevo disparo al agotarse.
- [x] Medir cero asignaciones/liberaciones en procesamiento, con control positivo de destrucción.
- [x] Registrar check completo/build Windows y reproducibilidad del incremento 9.2.
- [x] Publicar 7acc1db y verificar CI Linux/Windows del SHA exacto: run 42530699397.
- [x] 9.3 local: cargar/decodificar recursos fuera del callback y verificar propiedad/cierre; publicación/CI propia pendientes.
- [x] 9.3.a: fijar formatos, 16 MiB/archivo, presupuestos de preparación/coexistencia y cancelación; aplicados en 9.3.b–c.
- [x] 9.3.b: lector/preflight y decoder de recurso individual, con fixtures y medición de reservas.
- [x] Registrar check completo/build y reproducibilidad del lector 9.3.b.
- [x] 9.3.c: banco completo, permiso compartido hasta entrega/descarte y presupuesto agregado.
- [x] Registrar check completo/build y reproducibilidad del coordinador 9.3.c.
- [x] 9.3.d: matriz de fallos/cancelación, cierre en preparación e interleavings de entrega; memoria entre hilos.
- [x] Registrar check completo/build y reproducibilidad de 9.3.d.
- [x] 9.3.e: fixtures WAV → banco → Sampler offline y matriz de aceptación de formatos/límites.
- [x] Registrar check completo/build y reproducibilidad de 9.3.e.
- [x] 9.3.f: auditar aceptación y cerrar preparación local; checks/build 9.3.e y manifiesto de código/configuración.
- [x] Preparación 9.3 incluida en 4dc2c6c; CI Linux/Windows del SHA inspeccionada en run 42896571891 el 2026-11-11.
- [x] 9.4: integración local de transporte/headroom, outcomes del servicio e IPC/UI; aceptación física pendiente en 9.5.
- [x] 9.4.a: AudioEngine con sampler/headroom 1/16, rampas y transporte, resultados directos Copy y pruebas sin dispositivo.
- [x] Registrar check completo/build y evidencia de 9.4.a.
- [x] 9.4.b: sesiones manual/CPAL, propiedad/cierre del banco y outcomes acotados en servicio; hardware no abierto.
- [x] Registrar check completo/build y evidencia de 9.4.b.
- [x] 9.4.c: aplicación, worker de preparación/cancelación, DTO generados, IPC/ACL y controles UI con pruebas mock.
- [x] Registrar check completo/build Windows y manifiesto de 116 archivos de 9.4.c; hardware y CI nueva pendientes.
- [x] 9.4.d: auditoría por criterio, regresiones de enumeración/polling y protocolo 9.5; cierre local de integración.
- [x] Registrar check/build Windows de 9.4.d, 24 pruebas frontend y manifiesto de 116 archivos; sin CI remota ni hardware nuevos.
- [x] 9.5.a: sampler-bench y sampler-native-check opt-in, feature offline sin CPAL, contadores de asignaciones/liberaciones, probes todos los canales e histograma fijo; tests sin hardware.
- [x] Registrar check/build Windows, release focal/CLI nativa compilada, benchmarks offline de 24 casos y manifiesto de 119 archivos; sin medición física nueva.
- [x] 9.5.b: seis mediciones release Realtek/WASAPI, entradas mono/estéreo y 0/1/16 voces, IDs, cierre/reapertura y evidencia.
- [x] 9.5.b: registrar «Si se escucha» tras el último par mono/estéreo por Headphones Realtek; audibilidad confirmada, continuidad acústica sin medir.
- [x] 9.5.c: auditar huella de 120 archivos, logs/entradas/binario y CI Linux/Windows de 4dc2c6c; conservar límites e historial.
- [x] 9.5.c: cierre con regresiones/check/build de implementación, límites, CI de 4dc2c6c y escucha registrada en cierre-etapa-9.md.

## Etapa 10 — Mezclador de cuatro canales

- [x] 10.1: contrato de enrutamiento/ganancia/pan/mute, headroom, rampas, medidores y fixtures especificado en docs/mixer-contract.md.
- [x] 10.2: estado de dominio y mezcla opt-in, rutas capturadas, gain/pan/mute, rampas y política de salida con fixtures.
- [x] Verificar particiones y cero asignaciones/liberaciones de procesamiento; control positivo de destrucción PCM fuera del render.
- [x] Acumular picos de canal/master en ventanas de render con secuencia/frames, mono explícito y overflow sin mutación.
- [x] 10.3.a: sesiones mezcladas, controles por FIFO y agrupación de medidores por callback con observaciones Copy acotadas.
- [x] 10.3.a: verificar cola/IDs, pérdida de observaciones, chunks/conversiones, errores/reinicio, memoria y PCM en propietario.
- [x] 10.3.b: coordinar documento/aplicación con instalación de ajustes actuales, recibos offline/en vivo y edición posterior a aceptación.
- [x] 10.3.b: validar cola llena/errores sin mutación, preparación/cancelación, banco consumido, reapertura y ausencia de replay/auto Play.
- [x] 10.3.c: integrar DTO/IPC/ACL/UI y validar cuatro tiras de mezcla con fixtures.
- [x] 10.3.c: distinguir selección/recibos/targets/rampas, pérdida de sesión, errores, mono/estéreo y modo navegador.
- [x] 10.3.d: auditar aceptación integrada local y evidencia final de mezcla.
- [x] 10.3.d: contrastar cuatro WAV/canales y ciclo completo con particiones, pool/mono/estéreo/cancelación; corregir consulta inicial obsoleta y recibo offline.
- [x] 10.4.a: comandos mixer-bench/mixer-native-check y protocolo; release/gates, referencia de cuatro canales, lifecycle manual y 24 benchmarks offline.
- [x] 10.4.b: seis casos mixed nativos y seis reaperturas Speakers Realtek, 48000 Hz estéreo f32, fuentes mono/estéreo y 0/1/16 voces; evidencia conservada.
- [x] 10.4.b: registrar «Se escucha» tras la repetición solicitada mono/estéreo, 16 voces y cinco segundos de ventana, por Speakers Realtek.
- [x] 10.4.c: auditoría local de 136 fuentes, 21 artefactos, doce sesiones/24 benchmarks y Git/CI histórica; entrega revisable preparada.
- [x] 10.4.c: entregar revisión e7f543f e inspeccionar Linux/Windows success en run 43147510037 del SHA exacto.
- [x] Cerrar etapa 10 con escucha registrada, evidencia y CI propias; límites explícitos en cierre-etapa-10.md.

## Etapa 11 — Secuenciador de 16 pasos

- [x] 11.1: contrato de patrón, resolución, eventos, bucle, transporte, BPM y ediciones.
- [x] 11.1: modelo fijo de cuatro filas × 16 pasos, selección de slots y pruebas de dominio.
- [x] 11.2: programar eventos a offsets dentro del bloque e integrarlos con mezcla.
- [x] Redondeo hacia arriba y fase entera/fraccional exacta del BPM seleccionado.
- [x] Referencias racional/PCM, particiones, BPM, bucles, transporte, ediciones y errores atómicos.
- [x] 11.2: cero asignaciones/liberaciones instrumentadas y liberación PCM fuera del procesamiento.
- [x] 11.3.a: sesiones manuales/CPAL secuenciadas, FIFO Copy y snapshots observados.
- [x] 11.3.a: límites/IDs/pérdida/reinicio, chunks/conversión y memoria del adaptador.
- [x] 11.3.b: coordinación del documento/preparación y selección/aceptación/aplicación.
- [x] 11.3.b: instalación actual, rollback de cola llena, timeout inconcluso y lifecycle con WAV reales.
- [x] 11.3.c: DTOs/IPC/ACL y cuadrícula con posición observada.
- [x] 11.3.c: precisión u64/u128, permisos/orden/pérdida, build y edición/layout WebView2 sin abrir audio.
- [x] 11.3.d: beat WAV de referencia, auditoría de servicio/aplicación/IPC/UI y check/release/build.
- [x] 11.4.a: diagnósticos explícitos, 72 mediciones offline, lifecycle manual y generador/protocolo nativo.
- [x] 11.4.b: seis casos físicos y seis reaperturas Realtek/WASAPI, con controles y métricas.
- [x] 11.4.b: usuario confirmó «Si se escucha» tras la segunda repetición; cierre-etapa-11.md.
- [x] 11.4.c: auditoría, entrega `6c8c52e` y CI Linux/Windows de esa revisión; escucha confirmada en cierre-etapa-11.md.

## Etapa 12 — Persistencia y exportación de beat

- [x] 12.1: documento JSON v1, referencias relativas y rechazo de versiones no soportadas.
- [x] 12.2: guardar con copia de assets, abrir validando y errores sin perder selección/archivo.
- [x] 12.3: exportar beat completo con duración exacta y colas cut/finish, usando el mismo motor.
- [x] 12.4: flujo aplicación/CLI/IPC/UI y verificación real WebView2 de guardar/abrir/exportar.
- [x] 12.4: evidencia/verificación final, entrega `6c8c52e` y CI Linux/Windows correcta.

- [x] Corrección JSON: conservar bits de BPM/gain/pan, archivo real y 1000 documentos; check/release/build/WebView2 correctos.
- [x] CI Linux/Windows exacta de `4f126dc` correcta; cierre definitivo de 12 y evidencia-publicacion-precision-12.json.

## Etapa 13 — Clips y escenas

- [x] 13.1: modelo fijo de clips/escenas, referencias validadas y snapshots independientes.
- [x] 13.1: contrato de lanzamiento, cuantización, transporte y relación con formato/exportación.
- [x] 13.1: siete pruebas nuevas de dominio y verificación local registrada en etapa-13-modelo-clips-escenas.md.
- [x] 13.2: transiciones cuantizadas opt-in, orígenes por fila y una solicitud pendiente por fila.
- [x] 13.2: referencias independientes de eventos/PCM, particiones, transporte, overflow y memoria debug/release.
- [x] 13.3.a: sesiones de audio y solicitudes de launcher por la FIFO compartida, con estado aplicado y pérdida de observaciones.
- [x] 13.3.a: referencia por chunks/conversiones, FIFO/budget/IDs, memoria y propiedad de PCM en cierre/expiración/reapertura.
- [x] 13.3.b: Project/formato v2, migración explícita v1 y exportación de escena.
- [x] 13.3.b: grafo/dirty/round-trip/relocación/errores, PCM y colas de referencia, CLI y verificación local.
- [x] 13.3.c: coordinación de modo/documento/preparación/sesiones y recibos con rollback/pérdida explícitos.
- [x] 13.3.c: snapshots propios, timeout tras enqueue real sin compensación, guardado/export/reapertura sin replay y preparación bloqueada.
- [x] 13.3.d: DTO/bindings/IPC/ACL y editor/lanzamiento de clips con estado observado.
- [x] 13.3.d: check completo, 68 frontend, tres contratos IPC y build/WebView2 real; sin abrir hardware.
- [x] Implementar coordinación y controles manteniendo documento/reproducción separados.
- [x] 13.3.e: aceptación integrada local con WAV, archivos/exportación y lifecycle/orden IPC/UI.
- [x] 13.3.e: referencia independiente, debug/release, 72 frontend, check/build y WebView2 real con archivos.
- [x] 13.4.a: diagnósticos reproducibles y protocolo nativo de clips/escenas.
- [x] 13.4.a: 216 mediciones offline finales, referencias/memoria, release y lifecycle manual; README con imágenes y capacidades actuales.
- [x] 13.4.b: seis casos release y seis reaperturas WASAPI/Realtek, métricas y procedencia identificadas.
- [ ] 13.4.b: confirmación explícita de escucha de estas secuencias.
- [x] 13.4.c: revisión ca37f74 publicada, CI Linux/Windows correcta y paquete local con hashes/ejemplo trasladable.
- [ ] 13.4.c: cierre formal de 13 tras confirmar escucha del launcher.
- [x] Probar cambios con distintos bloques/tempos antes de planificar timeline/piano roll/automatización.
