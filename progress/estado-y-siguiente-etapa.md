# Estado verificado, objetivos y siguiente etapa

**Paso 3 de la entrega posterior a 19–21.** El arreglo admite regiones WAV junto
a los clips. Se pueden colocar, mover y recortar, guardar como proyecto v7 y
exportar tras reubicar el JSON con sus assets. [Contrato](../docs/wav-regions.md) ·
[Resultados y capturas](etapa-3-regiones-wav.md).

**Paso 2 del plan de interfaz implementado y verificado localmente.** Barra
persistente, editor según modo y vistas navegables por teclado. Pasaron 132
pruebas frontend, el check completo y el build Windows. WebView2 comprobó ocho
combinaciones de modo y tamaño con audio cerrado. [Resultados y capturas](etapa-2-reorganizacion-ui.md).
El flujo de regiones de audio se registra arriba.

**Paso 1 del plan de interfaz implementado y verificado localmente.** La apertura
protege cambios del documento y borradores del título. Pasaron el check completo,
el build Windows y la verificación en WebView2 con proyectos temporales y audio
cerrado. La [reorganización de la interfaz](etapa-2-reorganizacion-ui.md)
conserva esa protección.

**19–21 — Entrada MIDI y grabación:** tres flujos publicados en `99c92e2`,
con colas/buffers acotados, tomas explícitas, CLI y desktop.
[Reporte y límites de aceptación](etapas-19-21-entradas-grabacion.md).
Sin puertos MIDI inventariados; sin captura física de micrófono en esta aceptación.
CI Linux/Windows de esa revisión correcta. El usuario confirmó consolidar estas
etapas con pruebas sintéticas y enumeración. [Cierre y ajustes](cierre-19-21.md):
callback MIDI sin asignaciones al fallar, espera explícita del inicio de toma y
cancelación WAV con errores de limpieza observables. La aceptación física queda
fuera del alcance acordado. La consolidación `71aad86` pasó Linux headless y
Windows desktop en el [run 46250351221](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/46250351221).
El [plan actualizado](plan-siguientes-pasos.md) organiza el trabajo en protección
de ediciones, reorganización de la interfaz y regiones de audio.

**Exportación MIDI del piano implementada y verificada localmente:** SMF1,
CLI/IPC/panel, reimportación con pistas vacías y ZIP extraído comprobado.
[Reporte de entrega](exportacion-midi.md), [manifiesto](evidencia-exportacion-midi.json).
El incremento conserva JSON v6 y el motor de audio.

**Estado actual, 2026-11-28:** check completo, 110 frontend, 16 pruebas MIDI release,
GUI nativa y paquete extraído correctos. El usuario solicitó documentación,
imágenes, commit y push: [registro de entrega](entrega-exportacion-midi.md).
El [plan vigente](plan-siguientes-pasos.md) dio paso a la implementación local
de entrada MIDI (19), grabación MIDI (20) y captura de audio (21), registrada arriba.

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

**Estado vigente (2026-11-18 México):** [etapa 11 cerrada](cierre-etapa-11.md)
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

Revisión: 2026-11-12. **11.1 implementado localmente:**
[contrato y modelo del patrón](etapa-11-modelo-patron.md), con
[evidencia propia](evidencia-modelo-patron-11.1.json). **11.2 implementado localmente:**
[planificador y mezcla secuenciada](etapa-11-planificador.md), con
[evidencia propia](evidencia-planificador-11.2.json). 11.1–11.2 están en el commit
`1effd48`. **11.3.a implementado localmente:** [servicio](etapa-11-sesiones-secuenciador.md)
y [evidencia](evidencia-sesiones-secuenciador-11.3a.json).
11.3.a entregado en `2d4cc28`. **11.3.b implementado localmente:**
[aplicación](etapa-11-aplicacion-secuenciador.md) y
[evidencia](evidencia-aplicacion-secuenciador-11.3b.json).
**11.3.c implementado localmente:** [desktop](etapa-11-desktop-secuenciador.md)
y [evidencia](evidencia-desktop-secuenciador-11.3c.json).
**11.3.d aceptada localmente:** [referencia e integración](cierre-integracion-secuenciador-11.3d.md)
y [evidencia](evidencia-integracion-secuenciador-11.3d.json).
**11.4.a implementada localmente:** [diagnósticos y protocolo](etapa-11-diagnosticos-secuenciador.md)
y [evidencia](evidencia-diagnosticos-secuenciador-11.4a.json).
**11.4.b medida:** [seis casos físicos y reaperturas](etapa-11-medicion-nativa-secuenciador.md),
con escucha confirmada; [cierre de 11](cierre-etapa-11.md). **Etapa 12 implementada localmente:**
[persistencia/exportación](etapa-12-persistencia-exportacion.md).
Entrega `6c8c52e` y CI Linux/Windows correctas: 11.4.c completada y
[etapa 12 cerrada dentro de su alcance](cierre-etapa-12.md).
En esa revisión, tras confirmar la escucha de 11, el siguiente producto era 13.1.
El avance vigente hasta las cuatro entregas 14.3.b–14.4 se registra al inicio de este documento.
La [continuidad de esta ejecución](ejecucion-11.4b-12.md) registra tareas y resultados.

**Núcleo de mezcla 10.2 implementado localmente**, con
[reporte](etapa-10-mezclador-motor.md) y [huella propia](evidencia-mezclador-10.2.json).
**Servicio 10.3.a implementado localmente**, con [reporte](etapa-10-sesiones-mezclador.md)
y [huella propia](evidencia-sesiones-mezclador-10.3a.json). **Aplicación 10.3.b implementada localmente**, con
[reporte](etapa-10-aplicacion-mezclador.md) y [huella propia](evidencia-aplicacion-mezclador-10.3b.json).
**Desktop 10.3.c implementado localmente**, con [reporte](etapa-10-desktop-mezclador.md)
y [huella propia](evidencia-desktop-mezclador-10.3c.json). [Aceptación 10.3.d completada localmente](cierre-integracion-mezclador-10.3d.md),
con [huella propia](evidencia-integracion-mezclador-10.3d.json). [Diagnósticos 10.4.a implementados localmente](etapa-10-diagnosticos-mezclador.md),
con [huella propia](evidencia-diagnosticos-mezclador-10.4a.json). [Matriz nativa 10.4.b medida](etapa-10-medicion-nativa-mezclador.md): seis casos y seis reaperturas Speakers Realtek;
[evidencia](evidencia-nativa-mezclador-10.4b.json). [Auditoría local 10.4.c completada](auditoria-cierre-mezclador-10.4c.md), con
[manifiesto](evidencia-auditoria-mezclador-10.4c.json) y [entrega preparada](entrega-mezclador-etapa-10.md).
[Publicación 10.4.c](publicacion-mezclador-10.4c.md): implementación `e7f543f` entregada en main y CI Linux/Windows correcta.
**Etapa 10 cerrada dentro de su alcance:** usuario confirmó «Se escucha» tras la repetición del mezclador.
[Cierre](cierre-etapa-10.md) y [evidencia](evidencia-cierre-mezclador-10.json).
El contrato/modelo 11.1 y el motor secuenciado 11.2 están implementados localmente;
servicio secuenciado en 11.3.a, aplicación en 11.3.b e IPC/UI en 11.3.c.
La implementación de sampler publicada en `4dc2c6c` incluye trazas del
runner y generador de fixture 9.5.b. En la auditoría histórica, la API de GitHub confirmó ese SHA en main y ambos
jobs correctos en [run 42896571891](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/42896571891).
La [auditoría 9.5.c](auditoria-cierre-9.5c.md) verificó al cerrar el sampler los 120 archivos medidos y
los artefactos guardados. El usuario confirmó audibilidad tras la última repetición
con audífonos; [etapa 9 cerrada](cierre-etapa-9.md) dentro del alcance registrado. La implementación 10.2–10.4.a ya está entregada en e7f543f con CI propia;
la huella de etapa 9 se conserva como histórica y ya no describe el motor nuevo.
El kernel previo 7acc1db conserva su [CI Linux/Windows correcta](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/42530699397),
que no se atribuye a la revisión nueva. Ver [auditoría de configuración](revision-readme-configuracion.md).
Se contrastan código, pruebas y reportes existentes junto a seis mediciones
nativas Realtek nuevas; no se atribuye la CI de un SHA a otro. El orden original de
los hitos se conserva en el [documento inicial](rust-daw-bootstrap-prompt.md).

## Objetivos y estado real

| Objetivo                               | Qué está hecho                                                                                                                      | Qué falta                                                                                                                                             |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fundamento de escritorio/audio         | Etapas 1–6: workspace, motor separado, backend manual/CPAL, aplicación, IPC/DTO, UI, cierre, documentación y CI.                    | Validaciones físicas/plataformas adicionales, registradas como límites.                                                                               |
| Generar una señal verificable          | Etapas 7–8: senoide offline/WAV, salida nativa explícita, volumen y rampas.                                                         | Loopback acústico, unplug físico, estrés prolongado y otras configuraciones físicas.                                                                  |
| Reproducir samples en motor            | PCM/banco/preparación, AudioEngine, sesiones manual/CPAL, aplicación/IPC/UI y diagnósticos.                                         | Etapa 9 cerrada: mediciones, auditoría, CI de 4dc2c6c y audibilidad confirmada; límites físicos conservados.                                          |
| Groovebox de cuatro canales y 16 pasos | Secuenciador 4 × 16 y mezclador integrados con UI.                                                                                  | Etapas 10–11 cerradas dentro de su alcance; clips/escenas siguen en 13.                                                                               |
| Guardar, reabrir y exportar un beat    | JSON v1 portable y exportación del beat desde CLI/desktop.                                                                          | Corrección JSON publicada y CI Linux/Windows correcta; cierre de 12 registrado.                                                                       |
| Clips y escenas                        | Modelo, motor, sesiones, proyectos v2, UI, exportación de escena y mediciones nativas implementados.                                | Escucha de 13.4.b pendiente; entrega/CI verificadas para ca37f74.                                                                                     |
| Arreglo en línea de tiempo             | Modelo, motor, sesiones, JSON v3, editor y exportación implementados; aceptación integrada y diagnósticos propios.                  | Medición y paquete local verificados; faltan escucha y CI de 14.4. Piano roll y automatización ya tienen implementación y verificación local propias. |
| Piano roll                             | Cuatro pistas de notas, instrumento de senoide de 16 voces, proyecto v4, sesiones, exportación y editor implementados en 15.1–15.4. | 15.5: diagnóstico/matriz y entrega local verificados; faltan escucha/CI.                                                                              |
| Automatización                         | Modelo de volumen/pan, motor, sesiones, proyectos v5, exportación y editor implementados en 16.1–16.3.                              | 16.4 local verificada; cierre formal pendiente de escucha y CI del SHA publicado.                                                                     |

El objetivo de groovebox capaz de ejecutar un patrón se alcanza al cerrar 11; guardar,
reabrir y exportar ese beat corresponde a 12. Ambos flujos y el launcher de 13
ya están implementados, junto con arreglo, sesiones, proyecto v3, editor y exportación. La aceptación, medición y entrega local de 14.4 están verificadas; su cierre formal conserva escucha/CI pendientes.

Las 16 voces son capacidad de reproducción simultánea. No equivalen a cuatro
canales musicales de mezcla ni a 16 pasos de un patrón; esas funciones se
implementaron en 10 y 11. Mono/estéreo describe los canales PCM de entrada/salida.

## Evidencia contrastada

| Área                 | Evidencia                                                                                                                              | Resultado                                                                                                                                                  |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| PCM y voces          | [sample.rs](../crates/daw-engine/src/sample.rs), [sampler.rs](../crates/daw-engine/src/sampler.rs), suites de recursos/kernel/memoria. | Kernel completado: muestras desde memoria, sumas deterministas y recursos retenidos.                                                                       |
| AudioEngine/servicio | [audio](../crates/daw-audio/src/service.rs) y [reporte 9.4.b](etapa-9-sesiones-sampler.md).                                            | Sesiones manual/CPAL y FIFO/outcomes implementados con pruebas de adaptador sin hardware. UI/DTOs exponen sampler desde 9.4.c, con pruebas mock.           |
| IPC/UI               | [comandos](../src-tauri/src/ipc/command_names.rs) y [panel](../src/features/audio/AudioPanel.tsx).                                     | Sampler, mezcla, secuenciador, launcher, arreglo, piano y automatización con UI/IPC; selección/recibo/estado aplicado diferenciados.                       |
| Documento            | [daw-domain](../crates/daw-domain/src/lib.rs) y [formato](../docs/project-format.md).                                                  | El proyecto conserva patrones, mezcla, assets, clips, piano, automatización y bucles en v6. V7 agrega regiones WAV y el lector migra v1–v5.                |
| WAV                  | [export.rs](../crates/daw-cli/src/export.rs) y OfflineRender.                                                                          | Exporta senoide, patrón, escena inicial, arreglo y piano completos; aplica curvas desde un motor independiente de la sesión en vivo.                       |
| Carga WAV y banco    | [sample_loading.rs](../crates/daw-app/src/sample_loading.rs) y [cierre 9.3](cierre-preparacion-9.3.md).                                | Preparación cerrada localmente, con evidencia/manifiesto. Entrega a holder; Application 9.4.c mueve luego el banco a la sesión, sin I/O en controlador/RT. |
| Verificación previa  | [Reporte 9.2](etapa-9-voces.md), código 7acc1db y jobs enlazados.                                                                      | 59 tests headless, 64 workspace, 15 audio instrumentados, 13 frontend y nueve escenarios CLI; suites solapadas. Build y focales release registrados.       |

El historial de 9.x que sigue conserva resultados y pendientes de cada revisión;
no representa el estado actual del sampler, ya cerrado con escucha y CI.

El reporte de 9.3.c conserva su check de 77 pruebas headless/82 workspace y build.
9.3.d añade cuatro pruebas internas y tres instrumentadas de fallos/cancelación
y cierre entre hilos. Su check correcto registra 81 headless, 86 workspace, ocho de
memoria decoder/banco, 15 audio instrumentadas, 13 frontend y nueve escenarios
CLI, con build Windows correcto; su reporte registra alcance y resultados.
9.3.e añade cuatro pruebas de carga/reproducción completas y una matriz técnica
de aceptación. Su check correcto registra 85 headless, 90 workspace, ocho de memoria
decoder/banco, 15 audio instrumentadas, 13 frontend y nueve escenarios CLI;
build Windows correcto. Su reporte registra alcance y resultados.
9.4.a integra AudioEngine offline. Su check correcto registra 94 headless, 99
workspace, 16 audio instrumentadas, ocho memoria decoder/banco, 13 frontend y
nueve escenarios CLI; build Windows correcto. La huella nueva registra 111 archivos.
9.4.b conecta sesiones/outcomes y cierre de PCM en propietario. Su check registra:
101 headless, 108 workspace, 26 audio instrumentadas, ocho memoria decoder/banco,
13 frontend y nueve CLI; build Windows correcto. Manifiesto de 112 archivos.
Las suites se solapan. La CI enlazada arriba corresponde al kernel publicado,
no a estos cambios locales.

9.4.c conecta Application/DTO/IPC/UI con worker de carga/cancelación y resultados
por ID exacto. Check/build Windows correctos: 106 headless, 112 workspace,
26 audio instrumentadas, ocho memoria decoder/banco, 21 frontend y nueve CLI.
El [manifiesto actual](evidencia-desktop-9.4c.json) registra 116 archivos; ver
[reporte](etapa-9-aplicacion-sampler.md). 9.4.d audita/cierra localmente y añade tres regresiones de UI; ver
[cierre de integración](cierre-integracion-9.4.md). Mediciones 9.5.b ya registradas;
quedan escucha humana y consolidación 9.5.c.

La ejecución nueva de 9.4.d pasa check/build: 106 headless, 112 workspace,
26 audio, ocho memoria, 24 frontend y nueve CLI. El
[manifiesto actual](evidencia-integracion-9.4d.json) identifica 116 archivos;
los anteriores conservan sus snapshots, sin atribuirles esta nueva ejecución.

9.5.a entrega diagnósticos y benchmark offline. Check/build Windows correctos:
108 headless/114 workspace/29 audio/nueve diagnósticos CLI/ocho memoria/24 frontend/
nueve escenarios. Release y 24 casos de benchmark sin hardware correctos. El
[manifiesto actual 9.5.a](evidencia-diagnosticos-9.5a.json) registra 119 archivos;
[reporte](etapa-9-diagnosticos-sampler.md). Seis mediciones nativas 9.5.b ya correctas; ver [reporte](etapa-9-medicion-nativa.md). Escucha/9.5.c pendientes.

La distinción histórica entre kernel y app con mocks se completó con la
audición física registrada en el cierre de 9. Linux/macOS nativos y las
mediciones físicas no realizadas siguen como limitaciones explícitas.

## Plan por etapas

| Etapa   | Entrega                                              | Estado / aceptación                                                                                                                                                                                                                                                              |
| ------- | ---------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1–6     | Fundamento, audio, UI, pruebas, documentación y CI.  | Completadas dentro de su alcance registrado.                                                                                                                                                                                                                                     |
| 7       | Oscilador offline y WAV.                             | Completada; señal, frames/metadatos y errores verificados.                                                                                                                                                                                                                       |
| 8       | Oscilador nativo, controles y rampas.                | Completada; evidencia Windows y límites físicos registrados.                                                                                                                                                                                                                     |
| 9.1–9.2 | Recursos PCM, banco y voces.                         | Completadas; código 7acc1db con CI correcta.                                                                                                                                                                                                                                     |
| 9.3     | Preparar un banco desde WAV fuera del procesamiento. | Cerrada localmente en 9.3.f; implementación incluida en 4dc2c6c con CI correcta. Manifiesto histórico de 110 archivos conservado.                                                                                                                                                |
| 9.4     | Sampler en AudioEngine/CPAL y en la UI.              | 9.4.a–d implementados/auditados localmente con pruebas offline/adaptador/mock. Evidencia física queda en 9.5.                                                                                                                                                                    |
| 9.5     | Verificar y cerrar el sampler completo.              | Completada: mediciones, check/build, auditoría y CI de 4dc2c6c correctos; audibilidad confirmada por el usuario.                                                                                                                                                                 |
| 10      | Mezclador de cuatro canales.                         | Núcleo, servicio, aplicación y desktop implementados localmente; integración aceptada en 10.3.d; diagnósticos 10.4.a listos; matriz nativa 10.4.b correcta; implementación e7f543f entregada y CI correcta; escucha confirmada y etapa 10 cerrada dentro del alcance registrado. |
| 11      | Secuenciador de 16 pasos.                            | Cerrada dentro de su alcance; eventos dentro del bloque, BPM fraccional, transporte y control de deriva.                                                                                                                                                                         |
| 12      | Guardar/abrir y exportar el beat.                    | Cerrada dentro de su alcance; versionado, assets relativos, round-trip y WAV consistente.                                                                                                                                                                                        |
| 13      | Clips y escenas.                                     | Implementada, con mediciones nativas y entrega/CI verificadas; escucha pendiente para cierre formal.                                                                                                                                                                             |
| 14      | Arreglo en línea de tiempo.                          | Implementado y medido hasta editor/exportación, aceptación, diagnósticos y paquete local. Cierre 14.4 conserva escucha y CI pendientes.                                                                                                                                          |
| 15      | Piano roll e instrumento polifónico.                 | 15.1–15.4 implementadas y verificadas localmente; sigue 15.5.                                                                                                                                                                                                                    |
| 16      | Automatización de volumen y panorama.                | 16.1–16.3 verificadas localmente; sigue 16.4.                                                                                                                                                                                                                                    |

No se empieza mezclador/secuenciador antes de cerrar sampler. Las mediciones
de senoide y las pruebas con mock no sustituyen las pruebas nativas del sampler.

Las referencias inferiores a publicación/CI pendiente describen el estado local
de cada incremento fechado. Su implementación ya está incluida en `4dc2c6c`, cuya
CI se inspeccionó en esta auditoría; no se reescriben los manifiestos históricos.

## Historial de preparación e integración — Estado anterior al cierre de etapa 9

El estado actual y la confirmación auditiva se registran en el
[cierre de etapa 9](cierre-etapa-9.md). El desglose siguiente conserva sus hitos locales.

**Resultado:** suministrar WAV admitidos y obtener un SampleBank validado,
listo para integración posterior. 9.4.c incorpora los controles sampler a la UI;
guardar proyectos sigue en 12.

| Paso  | Trabajo                                                        | Aceptación                                                                                                                                        |
| ----- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| 9.3.a | Contrato especificado el 2026-11-09.                           | Formatos y presupuestos fijados; límites individuales aplicados en 9.3.b y agregados en 9.3.c, con memoria debug/release.                         |
| 9.3.b | Lector/decoder individual implementado localmente.             | Formatos/límites, cancelación, reserva exacta y propiedad verificados; 9.3.c añade coordinación del banco.                                        |
| 9.3.c | Coordinador implementado localmente.                           | Validación previa a I/O, carga ordenada, permiso de preparación/resultado, aritmética agregada y coexistencia real de bancos máximos verificadas. |
| 9.3.d | Fallos/cancelación/cierre verificados localmente.              | 17 casos en segundo asset, entrega/Read sincronizados, cierre de lectores y memoria en trabajador/receptor correctos debug/release.               |
| 9.3.e | Fixtures de extremo a extremo y matriz verificadas localmente. | 18 combinaciones × cuatro particiones, todos los códigos PCM16, bancos y límites reales; cuatro pruebas debug/release correctas.                  |
| 9.3.f | Auditoría y cierre local completados.                          | Criterios contrastados; check/build 9.3.e y manifiesto de código/configuración. Publicación/CI y etapa 9 completa siguen pendientes.              |

9.3.a está especificada en el [contrato de carga](../docs/sample-loading-contract.md)
y [reporte](etapa-9-contrato-carga.md): PCM16/float32 clásico/extensible, 16 MiB por
archivo, 4096 chunks, 64 KiB de buffers y 8 MiB extra para finalización. Preparación
máxima de datos: 136 MiB + 64 KiB; con banco activo: 264 MiB + 64 KiB. 9.3.c
aplica los límites agregados y prueba coexistencia de bancos máximos con el
contador de asignaciones. usage reporta techo conservador, no pico medido ni RSS.
9.3.b verifica la parte de archivo/recurso individual.
Se conservan los límites PCM ya implementados (1048576 frames/recurso y hasta
128 MiB/banco). PCM24/32, comprimidos y conversión de rate quedan fuera del
contrato inicial; cancelación cooperativa cada 256 frames y antes de entregar.

daw-app coordina política/preparación; un adaptador concreto lee/decodifica;
daw-engine recibe únicamente PCM validado. El decoder 9.3.b usa la biblioteca
estándar, sin dependencias nuevas o acceso a archivos dentro del motor.
9.3.b implementa el adaptador individual: formatos/límites por archivo, reserva
exacta y cancelación, con pruebas debug/release y round-trip del exportador real.
9.3.c añade coordinador de banco, permiso compartido hasta entrega/descarte y
presupuesto agregado. 9.3.d verifica fallos/cancelación, cierre y transferencia
entre hilos. 9.3.e verifica fixtures WAV → banco → Sampler offline,
oráculos de muestras/particiones y matriz de formatos/límites. 9.3.f cierra
preparación localmente con evidencia y limitaciones explícitas; ver
[cierre de preparación](cierre-preparacion-9.3.md). 9.4.a integra AudioEngine con
headroom 1/16, envolvente/transporte y resultados Copy, con pruebas offline;
9.4.b conecta sesiones manual/CPAL, propiedad/cierre del banco y outcomes en cola.
9.4.c añade worker de preparación/cancelación, aplicación/DTO/IPC/ACL y UI con
mocks, IDs/counters string y resultado solo para su command ID. Ver
[reporte de aplicación](etapa-9-aplicacion-sampler.md). 9.4.d cierra la
[aceptación integrada](../docs/sampler-integration-acceptance.md) localmente y
corrige enumeración fallida/polls solapados. 9.5.a implementa benchmark offline,
runner sampler opt-in y métricas de liberaciones/todos los canales/histograma. Ver
[reporte actual](etapa-9-diagnosticos-sampler.md). 9.5.b registra seis casos nativos y reaperturas en Realtek;
confirmación auditiva y consolidación/CI se completaron en el [cierre](cierre-etapa-9.md). El
[protocolo nativo](../docs/sampler-native-verification.md) define 9.5.b mediciones
y 9.5.c cierre/CI. Etapa 9 completada dentro de su alcance; mezcla cerrada con
mediciones, escucha confirmada y CI. 11.1–11.2 en `1effd48`, 11.3.a implementado
en `2d4cc28`; 11.3.b/c implementados, 11.3.d aceptada y diagnósticos 11.4.a
verificados y entregados. Matriz física 11.4.b medida, escucha confirmada; etapa 12
entregada en `6c8c52e`, con verificación/CI correctas y cierre registrado.
