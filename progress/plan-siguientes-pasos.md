# Plan de ejecución — Estado actual y siguientes etapas

## Plan de trabajo tras las etapas 19–21

| Orden | Entrega                                                                   | Criterio de aceptación                                                                                                                                                                                                |
| ----- | ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | Protección de cambios al abrir otro proyecto.                             | Guardar, descartar y cancelar son decisiones explícitas. Los fallos conservan el proyecto actual y el estado real de guardado.                                                                                        |
| 2     | Barra de proyecto y transporte, editor del modo activo y vistas de apoyo. | Abrir un proyecto deja visibles su editor y el transporte, con navegación por teclado a 1000 × 700 y 360 px. [Prompt de implementación](prompt-etapa-2-reorganizacion-ui.md).                                         |
| 3     | Contrato y primer flujo de regiones de audio.                             | Colocar, mover o recortar un WAV sintético, guardar, reabrir y exportar. La posición y duración se verifican tras mover el proyecto junto con su asset. [Prompt de implementación](prompt-etapa-3-regiones-audio.md). |

La numeración de este plan continúa el trabajo posterior a 19–21. Las fases
históricas del proyecto conservan sus números y reportes.

**Etapa 1 implementada y verificada localmente.** Se consulta el documento
vigente antes de abrir y se protege también el título que sigue en el formulario.
Guardar y abrir usa la ruta del proyecto actual o pide una ruta para el primer
guardado. Un fallo de apertura conserva el documento actual con el estado de
guardado que corresponda.

`npm run check` pasó con 127 pruebas frontend y nueve escenarios CLI. El build
debug de Windows y siete escenarios en WebView2 con proyectos temporales pasaron.
El caso de 120 a 121 BPM conservó la edición al cancelar con Escape y devolvió
el foco a Abrir proyecto. A 360 × 400, las tres decisiones quedaron visibles
y las rutas largas se pudieron consultar en el área desplazable del diálogo.
El audio permaneció cerrado. Estos resultados corresponden al cambio local
sobre `71aad86`.

**Etapa 2 implementada y verificada localmente.** La ventana tiene una barra
con proyecto, modo y transporte, editores según el modo y vistas secundarias.
Pasaron 132 pruebas frontend, el check completo y el build de Windows. En
WebView2 se comprobaron los cuatro modos en 1000 × 700 y 360 × 400, el teclado
y la protección de cambios. [Resultados y capturas](etapa-2-reorganizacion-ui.md).
La [etapa 3](etapa-3-regiones-wav.md) añade el flujo de regiones WAV en Arreglo,
desde la importación y el recorte hasta la reapertura portable y la exportación.

## Contexto de la entrega 19–21

Importación MIDI 18.1–18.4 entregada en `560d965`;
exportación SMF1 del piano implementada y verificada localmente, junto con CLI,
IPC/panel y reimportación de pistas vacías. El usuario solicitó actualizar la
documentación con imágenes y consolidar los cambios mediante commit y push.

**Continuación autorizada:** el usuario pidió ejecutar las tres etapas 19–21.
Entrada MIDI, tomas y captura WAV están publicadas en `99c92e2`, con CI Linux y
Windows correcta para ese SHA; ver
[reporte de aceptación y límites físicos](etapas-19-21-entradas-grabacion.md).
La exportación/documentación anterior quedó publicada en `ca4d7d6`.
La aceptación de 19–21 queda acotada por la confirmación del usuario:
**sin controlador, solo pruebas sintéticas y enumeración**. Las comprobaciones
físicas se conservan como trabajo posterior, fuera de esta entrega acordada.
El usuario confirmó completar y consolidar 19–21; el [cierre](cierre-19-21.md)
registra los tres ajustes. La consolidación `71aad86` pasó ambos jobs en el
[run 46250351221](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/46250351221).

## Entrega vigente — Etapas 19–21

- [x] Adaptador de puertos MIDI, cola timestamped, instrumento y observación.
- [x] Tomas MIDI acotadas con conteo, revisión, cuantización y aceptación atómica.
- [x] Captura WAV finita con trabajador de disco y preparación como sample.
- [x] Aplicación, CLI, DTOs/IPC/ACL, panel y fixture reproducible sin hardware.
- [x] Pruebas dedicadas de notas/PCM, fallos y memoria de callback.
- [x] Publicación `99c92e2` y CI Linux/Windows del SHA exacto correcta.
- [x] Consolidación: errores MIDI sin asignaciones, espera de confirmación de toma y limpieza WAV observable.
- [x] CI Linux headless y Windows desktop de `71aad86` completada correctamente.
- [ ] Aceptación física MIDI: no se inventariaron puertos/controladores.
- [ ] Captura física/loopback de audio: no ejecutada en la aceptación automatizada.

El check completo, build, GUI/paquete y evidencia de esta revisión se registran
en el reporte propio. El cierre físico de 19.4/20.4/21.4 queda separado de la
implementación y de las pruebas sintéticas; no se infiere escucha.

## Entrega anterior — Intercambio de archivos MIDI

- [x] Exportar notas, velocidad, tempo y duración completa en SMF1 a 96 PPQN.
- [x] Mantener cuatro pistas/canales y silencio final; reimportar filas vacías.
- [x] Validar solapamientos, aceptar redondeo explícito y evitar sobreescrituras.
- [x] CLI, DTOs/bindings, permisos IPC y panel con revisión vigente.
- [x] Check completo, 110 frontend y 16 pruebas MIDI release; GUI nativa y ZIP extraído.
- [x] Guía, contrato, ejemplo JSON/MIDI, capturas 1000/360 y manifiesto.

[Reporte](exportacion-midi.md), [evidencia local](evidencia-exportacion-midi.json)
y [registro de entrega](entrega-exportacion-midi.md). Los resultados remotos
se atribuyen únicamente al SHA comprobado después del push. El paquete portable
es un artefacto local, independiente de la publicación del código en Git.

## Alcance ejecutado después del intercambio MIDI

Las etapas 19–21 se propusieron al publicar el intercambio MIDI; el usuario
autorizó después su ejecución. El código y la aceptación local se detallan en
el reporte nuevo; las fases siguientes conservan los criterios definidos.

| Etapa                     | Alcance                                                                                                     | Resultado esperado                                                                                 |
| ------------------------- | ----------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| 19 — Entrada MIDI en vivo | Enumerar/seleccionar puertos de entrada y monitorizar note-on/off con el instrumento de piano existente.    | Tocar desde un controlador, observar recepción y recuperarse de desconexiones sin notas atascadas. |
| 20 — Grabación MIDI       | Armar una pista y capturar una toma vinculada al transporte; aceptar o descartar antes de reemplazar notas. | Una interpretación editable, guardable en JSON y exportable como MIDI/WAV.                         |
| 21 — Captura de audio     | Seleccionar una entrada y grabar una toma WAV finita, con formato y duración explícitos.                    | Archivo reproducible y recuperable sin escritura de disco dentro del callback.                     |

### Etapa 19 — Entrada MIDI en vivo

1. **19.1 — Contrato:** puertos, canales, note-on/off y note-on de velocidad cero;
   política explícita para sustain, controles/programas no soportados y desconexión.
2. **19.2 — Adaptador y motor:** recibir fuera del callback, transferir eventos con
   marcas de tiempo mediante una cola acotada y programar el piano sin depender de
   temporizadores de UI. Definir conversión temporal y recuperación ante saturación.
3. **19.3 — Aplicación/UI:** seleccionar puerto y pista de destino, activar/cerrar
   monitorización y mostrar recepción, pérdidas y errores observados.
4. **19.4 — Aceptación:** fixtures sin hardware, límites/memoria, note-offs y cierre;
   luego teclado o puerto virtual identificado, desconexión/reapertura, GUI y CI.

**Criterio de salida:** entrada de notas/velocidades funcional sin bloqueos, I/O
ni asignaciones en render; cierre y fallo liberan las voces. La disponibilidad
de un controlador físico se registra como condición de la aceptación física.

### Etapa 20 — Grabación MIDI

1. **20.1 — Contrato de toma:** armado, inicio/final, conteo previo, modo de reemplazo,
   conversión a 96 ticks por negra y límites actuales de cuatro filas × 64 notas.
2. **20.2 — Captura:** registrar con el reloj de audio/transporte y datos acotados;
   definir Pausa/Stop, notas sostenidas al final, bucles y saturación sin truncar
   silenciosamente ni sobrescribir el piano existente.
3. **20.3 — Edición/persistencia:** revisar y aceptar/descartar atómicamente la toma;
   cuantización como opción explícita y conservación del contenido previo al fallar.
4. **20.4 — Aceptación:** referencias de notas/ticks entre particiones y tempos,
   guardado/reapertura, exportación/reimportación MIDI y WAV, GUI y prueba física.

**Criterio de salida:** una toma queda editable y portable, con las pérdidas o
limitaciones visibles. Si hace falta ampliar capacidad o formato, se define la
migración antes de cambiar el documento; la grabación no añade un mapa de tempo.

### Etapa 21 — Captura de audio

1. **21.1 — Contrato:** entrada mono/estéreo, frecuencia de sesión, duración y tamaño
   máximos, monitorización y significado de latencia/compensación medible.
2. **21.2 — Servicio:** buffers preasignados entre captura y trabajador de disco,
   WAV finalizable, contadores de desbordamiento y cierre/cancelación recuperables.
3. **21.3 — Aplicación/UI:** dispositivo/canales, armado, controles de toma, medidores
   y resultado guardado; incorporar el WAV al flujo de assets admitidos.
4. **21.4 — Aceptación:** señal sintética/loopback, integridad del archivo y formato,
   fallos de disco/dispositivo, reapertura, pruebas release/memoria y GUI/paquete.

**Criterio de salida:** toma WAV completa con errores observables y archivos
preexistentes protegidos. No se asume resampling, pistas de audio en la línea de
tiempo ni compensación de latencia sin sus contratos y pruebas propios.

Después: pistas de audio y edición de regiones, efectos/ruteo, mapas de tempo,
plugins VST/CLAP y time stretching, con alcance y prioridades por definir.

## Historial de planes y entregas

**18.1–18.4 — Importación de archivos MIDI:** [reporte](etapas-18.1-18.4.md), [plan](plan-etapa-18.md).
SMF 0/1 PPQN, selección de partes pista/canal, vista previa, importación atómica
y persistencia v6 con el instrumento existente. El reporte registra comprobaciones,
paquete y publicación. Grabación, puertos MIDI y mapas de tempo siguen pendientes.

**17.5.a–d implementadas y verificadas localmente:** [diagnósticos y entrega de navegación](etapa-17.5-navegacion.md).
144 casos offline, 18 casos físicos y 18 reaperturas Realtek/WASAPI con piano/arreglo,
rangos fuera de rejilla y automatización activa. GUI/exports y ZIP extraído verificados;
gates release en CI Linux/Windows. Escucha explícita y CI publicada siguen pendientes.
En ese incremento se acordó continuar con importación MIDI 18.1–18.4, ya entregada.

**17.1–17.4 implementadas y verificadas localmente:** [posición y bucles](etapas-17.1-17.4.md).
Piano/arreglo, automatización alineada, proyecto v6/migración v1–v5, comandos
observados y editor. Check completo, 92 frontend, contratos release/memoria y
aceptación WebView2/native piano correctos. La verificación propia de 17.5 se registra arriba; la escucha histórica se conserva separada.

## Plan histórico: 16.4 — Verificación y cierre de automatización

**Estado actualizado:** los cuatro pasos tienen implementación y evidencia local en
el [reporte 16.4](etapa-16.4-automatizacion.md). Diagnósticos, matriz activa,
aceptación GUI/paquete y consolidación local verificados; escucha explícita y CI
del SHA publicado siguen pendientes. La tabla conserva el alcance y criterios
acordados, sin dar por cumplida la aceptación remota.

| Paso                                | Trabajo                                                                                                                                                                                                             | Criterio de salida                                                                                                                                                                                        |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 16.4.a — Diagnósticos reproducibles | Agregar benchmark y runner de automatización con curvas activas de volumen/pan, lineal/hold y carga de ocho curvas × 32 puntos. Contrastar PCM, reloj, límites, mute y transporte con una referencia independiente. | Resultados por caso, equivalencia entre particiones, medición release y ausencia de asignaciones/liberaciones en procesamiento. La referencia dedicada complementa los tests de motor existentes.         |
| 16.4.b — Matriz nativa              | Ejecutar los casos en un dispositivo/configuración identificados, incluyendo Play/Pause, tempo, Stop, final y reapertura. Solicitar observación de escucha durante la prueba.                                       | Logs y hashes de binario/fuentes, callbacks/carga/plazos y memoria registrados, y respuesta de escucha explícita o pendiente documentado. La matriz del piano con curvas desactivadas no cubre este paso. |
| 16.4.c — Aceptación y paquete       | Revalidar edición, guardado v5, migraciones v1–v4, traslado/reapertura y exportación con curvas. Preparar y extraer un paquete con el build final y ejemplos portables.                                             | GUI/CLI extraídas verificadas, exportaciones deterministas y capturas/manifiesto correspondientes a la revisión final. El preview 16.4 incluye la CLI medida y se verificó tras extraer.                  |
| 16.4.d — Entrega y cierre           | Consolidar documentación/evidencia, crear la revisión de entrega y, cuando se publique, verificar CI Linux/Windows de ese SHA exacto.                                                                               | Cierre basado en los resultados propios de automatización; escucha y CI pendientes continúan abiertos hasta disponer de evidencia.                                                                        |

El commit local `c2cef17` incluye piano 15.1–15.5 y automatización 16.1–16.3,
con documentación, pruebas, capturas y ejemplos. Los manifiestos existentes son
registros previos al commit: sus hashes y resultados históricos se conservan.
El commit de entrega 16.4 tampoco publica el repositorio ni ejecuta CI remota.

Siguen separados los pendientes de escucha de clips/arreglo/piano y la CI de
las entregas que aún no se han publicado. Después de 16.4 se definirá el
siguiente hito de producto. Esa decisión se concretó después en navegación
17.1–17.4, implementada según el reporte nuevo. MIDI externo, grabación y
plugins siguen fuera del alcance actual.

## Historial del plan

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

Fecha: 2026-11-11. Base local revisada: `4dc2c6c2e0882b8f131b68088feffa8def84ba83`.
Al revisar, el árbol estaba limpio y `main` coincidía con la referencia local
`origin/main`. La planificación inicial no consultó el remoto ni su CI.
La ejecución posterior del 2026-11-11 confirmó `main` remoto y ambos jobs correctos
de `4dc2c6c` en run 42896571891, y auditó huella/artefactos; ver
[auditoría 9.5.c](auditoria-cierre-9.5c.md). Después de repetir la prueba con
audífonos, el usuario confirmó «Si se escucha»: [etapa 9 cerrada](cierre-etapa-9.md).
El [contrato 10.1](../docs/mixer-contract.md) y el
[núcleo 10.2](etapa-10-mezclador-motor.md) están implementados localmente.
[Servicio 10.3.a](etapa-10-sesiones-mezclador.md) y
[aplicación 10.3.b](etapa-10-aplicacion-mezclador.md) completados localmente.
[Desktop 10.3.c](etapa-10-desktop-mezclador.md) también completado localmente.
[Aceptación 10.3.d](cierre-integracion-mezclador-10.3d.md) completada. [Diagnósticos 10.4.a](etapa-10-diagnosticos-mezclador.md) listos. [Matriz nativa 10.4.b medida](etapa-10-medicion-nativa-mezclador.md); etapa 10 cerrada con escucha y CI en [cierre](cierre-etapa-10.md).

Este documento concreta las próximas entregas del
[plan general](plan-etapas-7-13.md), sin cambiar su orden ni dar por realizadas
las tareas propuestas. Las etapas 1–10 están completadas dentro de su alcance;
núcleo, servicio, aplicación y desktop hasta 10.3.c están implementados;
aceptación integrada, verificación nativa y cierre 10.4 completados dentro del alcance registrado. Los reportes anteriores conservan su evidencia fechada.

## Cierre 9.5.b–c — Completado el 2026-11-11

Objetivo: cerrar el sampler integrado con evidencia de la revisión entregada
antes de introducir el mezclador. Las seis mediciones Realtek/WASAPI ya están
[registradas](etapa-9-medicion-nativa.md). Auditoría/CI y confirmación de audibilidad
ya completadas; el desglose siguiente documenta el trabajo realizado.

1. **Auditar la revisión actual y su CI.** Identificar el SHA remoto y los jobs
   `headless-linux` y `desktop-windows` que corresponden a esa revisión. Registrar
   enlaces y resultados; corregir fallos si aparecen. La CI de un commit anterior
   no valida los cambios posteriores. Comprobar qué verificaciones ya cubren
   exactamente el código actual antes de decidir cuáles hay que repetir.
2. **Completar la observación de escucha.** Coordinar una sesión de sampler con
   quien pueda escuchar la salida física. Registrar fecha, dispositivo, entradas,
   controles ejercitados y lo que esa persona observe, incluidos cortes o errores.
   Si hay que repetir la sesión para obtener esa observación, seguir el
   [protocolo nativo](../docs/sampler-native-verification.md). No atribuir escucha
   a los contadores ni a los probes; sin confirmación este punto sigue pendiente.
3. **Consolidar la evidencia.** Contrastar criterios con logs, manifiesto,
   resultados por ID y lifecycle. Mantener separados resultados de procesamiento,
   escucha y continuidad acústica. Conservar como límites explícitos loopback,
   desconexión física, estrés prolongado, otros dispositivos/formatos y plataformas
   nativas no verificadas. Repetir las pruebas afectadas si se corrige código y
   completar check/build sobre la revisión final según el protocolo.
4. **Actualizar el estado y cerrar.** Alinear README, checklist, auditoría de
   estado y plan general con Git: `4dc2c6c` ya contiene las trazas y evidencia
   antes descritas como cambios locales. Crear el reporte de cierre 9.5.c con
   aceptación, SHA, comandos/resultados y CI inspeccionada. Distinguir revisiones
   de implementación y documentación si son distintas.

**Criterio de salida:** escucha registrada, verificaciones correspondientes
correctas, ambos jobs del SHA entregado inspeccionados, evidencia trazable y
checklist coherente. Un fallo o dato pendiente se registra antes de declarar
cerrada la etapa. Este plan no ejecuta commit, push ni publicación.

**Etapa 10 cerrada dentro de su alcance:** usuario confirmó «Se escucha» tras la repetición del mezclador.
[Cierre](cierre-etapa-10.md) y [evidencia](evidencia-cierre-mezclador-10.json).
**11.1 implementado localmente:** [contrato y modelo del patrón](etapa-11-modelo-patron.md).
**11.2 implementado localmente:** [planificador y mezcla secuenciada](etapa-11-planificador.md).
**11.3.a implementado localmente:** [servicio secuenciado](etapa-11-sesiones-secuenciador.md).
**11.3.b implementado localmente:** [aplicación](etapa-11-aplicacion-secuenciador.md).
**11.3.c implementado localmente:** [desktop](etapa-11-desktop-secuenciador.md).
**11.3.d aceptada localmente:** [beat de referencia e integración](cierre-integracion-secuenciador-11.3d.md).
**11.4.a implementada localmente:** [diagnósticos y protocolo](etapa-11-diagnosticos-secuenciador.md).
**11.4.b medida:** [seis casos físicos y reaperturas](etapa-11-medicion-nativa-secuenciador.md), escucha confirmada; [cierre](cierre-etapa-11.md).
**Etapa 12 implementada localmente:** [persistencia/exportación](etapa-12-persistencia-exportacion.md).
[12 cerrada](cierre-etapa-12.md), entrega `6c8c52e` y CI Linux/Windows correcta.
Escucha de 11 confirmada; siguiente producto 13.1. [Continuidad](ejecucion-11.4b-12.md).

El modelo 11.1 y el planificador con offsets de bloque 11.2 están implementados.
11.3.a ya conecta sesiones, FIFO y estado observado; 11.3.b coordina el documento
y la instalación; 11.3.c expone IPC/cuadrícula. 11.3.d completa la aceptación
local con WAV reales y referencias independientes. Cierre nativo/entrega 11.4 completado;
ver cierre-etapa-11.md.
La [etapa 11 está cerrada](cierre-etapa-11.md) dentro de su alcance.

## Etapa 10 — Mezclador de cuatro canales

Objetivo: controlar cuatro canales musicales y obtener una salida mezclada
verificable. Los 16 slots y las 16 voces del sampler no representan estos canales.

| Paso                | Entrega                                                                                              | Aceptación                                                                                                                                                            |
| ------------------- | ---------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 10.1 — especificado | Contrato de mezcla: enrutamiento por slot, pool global, gain/pan/mute, headroom, rampas y medidores. | Contrato y fixtures definidos; núcleo 10.2 y desktop 10.3.c locales, aceptación integrada 10.3.d local; etapa 10 cerrada con mediciones, CI y audibilidad confirmada. |
| 10.2 — local        | Modelo de cuatro canales, rutas capturadas, gain/pan/mute, rampas y medidores por render.            | Fixtures independientes, particiones y memoria verificadas; ver etapa-10-mezclador-motor.md.                                                                          |
| 10.3                | Comandos de aplicación/servicio, DTO/IPC y cuatro tiras de mezcla en UI.                             | Controles aplicados y observados de forma coherente; medidores calculados sobre señal real y telemetría acotada.                                                      |
| 10.4                | Verificación integrada y cierre.                                                                     | Pruebas de mezcla y regresiones de sampler/transporte, check/build, comprobación nativa correspondiente y CI de la revisión entregada.                                |

10.1 fija rutas iniciales slot % 4 y captura de destino al disparar, conservando
el pool global de 16 voces. 10.2 ya contrasta muestras, estado y memoria; el siguiente trabajo conecta
el render con nuevos comandos y UI.

Desglose del próximo incremento:

1. **10.3.a — Servicio de audio, completado localmente:** sesiones mezcladas con ajustes Copy,
   encolar controles/rutas por la FIFO existente y agrupar medidores sobre todos
   los chunks de cada callback. Verificar pérdidas/overflow, reinicio y propiedad PCM.
2. **10.3.b — Aplicación, completado localmente:** documento seleccionado,
   aceptación de cola y estado aplicado diferenciados,
   inicializar la sesión con ajustes explícitos y propagar errores sin confundir
   aceptación de cola con aplicación efectiva.
3. **10.3.c — Desktop, completado localmente:** ampliar DTO/IPC/ACL y bindings; exponer cuatro tiras con
   gain/pan/mute, rutas y niveles, conservando modo navegador y lifecycle.
4. **10.3.d — Aceptación local, completada:** fixtures de sesión/aplicación, pruebas mock/UI,
   check/build y reporte. Medición/escucha nativa y CI exacta cierran etapa 10 en 10.4.

10.4 se desglosa en: **a, implementado localmente**, herramientas/protocolo y
benchmarks offline; **b, matriz física medida y escucha confirmada**, seis casos/reaperturas; **c, auditoría/entrega/CI de implementación completadas**,
con [descripción revisable](entrega-mezclador-etapa-10.md) antes del cierre. No se atribuyen
mediciones del sampler original al camino mezclado.

## Etapa 11 — Secuenciador de 16 pasos

Objetivo: reproducir un patrón de cuatro canales a tempo controlado.

**11.1 completado localmente el 2026-11-12**, con
[contrato](../docs/sequencer-contract.md), [reporte](etapa-11-modelo-patron.md) y
[evidencia](evidencia-modelo-patron-11.1.json). **11.2 implementado localmente**,
con [reporte](etapa-11-planificador.md) y [evidencia](evidencia-planificador-11.2.json).
Servicio 11.3.a implementado localmente: [reporte](etapa-11-sesiones-secuenciador.md)
y [evidencia](evidencia-sesiones-secuenciador-11.3a.json). Aplicación 11.3.b implementada:
[reporte](etapa-11-aplicacion-secuenciador.md), [evidencia](evidencia-aplicacion-secuenciador-11.3b.json).
IPC/UI 11.3.c implementados localmente: [reporte](etapa-11-desktop-secuenciador.md)
y [evidencia](evidencia-desktop-secuenciador-11.3c.json).
Aceptación integrada 11.3.d [completada localmente](cierre-integracion-secuenciador-11.3d.md).

| Paso | Entrega                                                                                | Aceptación                                                                                                                                  |
| ---- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| 11.1 | Contrato y modelo de patrón: pasos, resolución musical, eventos, repetición y edición. | Semántica definida para Play/Pause/Stop, cambios de BPM y aplicación de ediciones durante reproducción.                                     |
| 11.2 | Planificación de eventos con offsets dentro del bloque.                                | Sin eventos perdidos/duplicados en límites; política de redondeo y deriva probada con tempos fraccionales y distintas particiones.          |
| 11.3 | Aplicación/IPC y cuadrícula de cuatro filas por 16 pasos.                              | Editar, reproducir y observar posición; los eventos musicales se programan en el motor y la UI refleja su estado.                           |
| 11.4 | Patrón completo de referencia y cierre.                                                | Audio y eventos esperados en varios BPM/bloques; integración con mixer, regresiones, check/build, verificación nativa y CI correspondiente. |

**Hito de producto:** al cerrar 11 se puede crear y reproducir un beat en memoria.
Guardar ese beat y exportarlo pertenecen a 12.

Desglose de 11.3: **11.3.a/b/c completados localmente; siguiente 11.3.d**.

1. **11.3.a — Servicio de audio, implementado localmente:** sesiones secuenciadas manuales/CPAL, patrón instalado
   explícitamente, controles Copy por la FIFO existente y snapshot observado.
   Aplicar comandos una vez al inicio del callback; comprobar chunks, pérdida,
   overflow y propiedad del PCM al cerrar/reabrir.
2. **11.3.b — Aplicación, implementada localmente:** Project seleccionado, cola aceptada y estado aplicado
   diferenciados; preparación/cancelación y sesiones con patrón/tempo/mezcla
   actuales. Errores/cola llena sin mutar el documento.
3. **11.3.c — Desktop, implementado localmente:** DTOs/bindings/IPC/ACL y cuadrícula 4 × 16 con slots por fila y
   playhead observado; ninguna nota programada desde un temporizador de UI.
4. **11.3.d — Aceptación local, completada:** dos casos nuevos con 42 combinaciones
   de WAV/PCM/documento/sesión, auditoría de lifecycle/errores/IPC/UI, check,
   release y build. [Reporte](cierre-integracion-secuenciador-11.3d.md).

El cierre 11.4 se ejecutará en este orden:

1. **11.4.a — Diagnósticos y protocolo, completados localmente:** comandos explícitos,
   referencia PCM/eventos, 72 mediciones offline release y memoria verificada;
   runner nativo probado con backend manual y generador de cuatro WAV con hashes.
   [Reporte](etapa-11-diagnosticos-secuenciador.md) y protocolo listos para 11.4.b.
   Los benchmarks de sampler/mezclador no inicializan
   el secuenciador y no se reutilizan como medición de este camino.
2. **11.4.b — Matriz física y escucha:** medir dispositivo/configuración reales,
   controles, errores/reaperturas y audición identificada. Conservar los límites
   de loopback, desconexión física, duración y otras plataformas.
3. **11.4.c — Auditoría y entrega:** consolidar evidencia de la revisión final,
   verificar check/build y CI del SHA entregado, y cerrar solo al cumplir criterios.

## Etapa 12 — Guardar, abrir y exportar beats

| Paso | Entrega                                                                       | Aceptación                                                                                                                              |
| ---- | ----------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| 12.1 | Esquema versionado del proyecto con patrones, mezcla y referencias a samples. | Reglas de rutas relativas, compatibilidad y migración explícitas; documento separado del estado transitorio de reproducción.            |
| 12.2 | Guardar/abrir mediante adaptadores fuera del callback.                        | Round-trip conserva el proyecto; errores claros de versión, archivo inválido, escritura y assets ausentes.                              |
| 12.3 | Render offline del proyecto y exportación WAV del beat.                       | Reutiliza sampler, mezcla y secuenciador; duración, repeticiones y colas de samples definidas; muestras consistentes entre particiones. |
| 12.4 | Flujo integrado y cierre.                                                     | Crear beat, guardar, cerrar, reabrir y exportar con fixtures reproducibles, check/build y CI de la entrega.                             |

**Hito de producto:** sesión musical recuperable y beat exportable.
12.1–12.3 y el flujo local de 12.4 ya están implementados y probados; ver
[reporte](etapa-12-persistencia-exportacion.md). Entrega/CI correctas y etapa 12
entregada inicialmente; escucha de 11 confirmada. La corrección JSON tiene seguimiento propio. [Continuidad](ejecucion-11.4b-12.md).

## Etapa 13 — Clips y escenas

**13.1 completado localmente el 2026-11-13:** [contrato](../docs/clips-scenes-contract.md)
y [reporte](etapa-13-modelo-clips-escenas.md). Dominio independiente de Project:
cuatro filas × 16 clips y 16 escenas, Keep/Stop/Launch, cuantización Step/Beat/Bar,
referencias seguras y conversión explícita del patrón. Integración con documento
y migración v1→v2 en 13.3. Desktop y aceptación integrada se completaron después en 13.3.d–e.

| Paso         | Entrega                                                                             | Aceptación                                                                                                     |
| ------------ | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| 13.1 — local | Modelo de clips/escenas y reglas de lanzamiento, parada y cuantización.             | Siete pruebas nuevas; relación explícita con patrones, transporte y futuro formato v2.                         |
| 13.2 — local | Transiciones programadas dentro del motor.                                          | Cuantización, orígenes independientes, supersesión, PCM/eventos de referencia, transporte, overflow y memoria. |
| 13.3         | Edición/lanzamiento desde aplicación/UI e integración con persistencia/exportación. | Estado solicitado y observado coherentes; semántica de guardar y exportar definida para clips/escenas.         |
| 13.4         | Verificación de sesiones y cierre.                                                  | Secuencias de lanzamiento/transición reproducibles, regresiones, check/build y CI correspondiente.             |

Timeline, piano roll y automatización se planifican después. Grabación, MIDI
externo, plugins y time-stretching mantienen su alcance posterior.

**13.2 completado localmente:** [reporte](etapa-13-transiciones-motor.md).
El reloj exacto compartido y orígenes por fila conservan fases independientes;
solicitudes Copy, una pendiente por fila, escenas atómicas y reemplazo por orden
de llamadas. Servicio/FIFO, aplicación y UI se conectan en 13.3.

Desglose de **13.3**: **a/b/c/d implementados y e aceptada localmente**;
los diagnósticos posteriores de 13.4.a también están implementados.

1. **13.3.a — Servicio de audio, implementado localmente:** sesiones launcher manuales/CPAL explícitas,
   solicitudes Copy por la FIFO compartida, presupuesto por callback e IDs de
   comando separados de los IDs de solicitud del motor. Snapshot aplicado,
   supersesión, pérdida, validación del callback completo y cierre/reapertura;
   referencias por chunks/conversiones y propiedad/memoria verificadas.
   [Reporte](etapa-13-sesiones-clips.md) y [contrato](../docs/launcher-service.md).
2. **13.3.b — Documento y archivos, implementado localmente:** integrar launcher/modo/cuantización/escena
   inicial en Project y formato v2; migración v1 explícita, round-trip sin pérdida,
   referencias relativas, errores atómicos y exportación offline de escena.
   [Reporte](etapa-13-proyectos-escenas.md) y [contrato](../docs/project-format.md).
3. **13.3.c — Aplicación, implementada localmente:** coordinar edición, preparación, sesiones y solicitudes;
   selección/aceptación/aplicación separadas, cola llena sin mutación ni replay.
   [Reporte](etapa-13-aplicacion-clips.md) y [contrato](../docs/launcher-application.md).
4. **13.3.d — Desktop, implementado localmente:** DTOs/bindings/IPC/ACL y edición/lanzamiento con fases
   observadas, errores/pérdida y compatibilidad con modo patrón/navegador.
   [Reporte](etapa-13-desktop-clips.md), [contrato](../docs/launcher-desktop.md) y [guía](../howToRunThis/10-clips-escenas.md).
5. **13.3.e — Aceptación integrada local, completada:** fixtures WAV, archivos/exportación,
   lifecycle, orden IPC/UI y verificaciones/build antes de diagnósticos 13.4.
   [Aceptación y correcciones](cierre-integracion-clips-13.3e.md).

Desglose de **13.4**: a implementada localmente; b medida con escucha pendiente; entrega/CI de c verificadas y cierre pendiente:

1. **13.4.a — Diagnósticos, implementados localmente:** benchmark y protocolo nativo reproducibles con WAV,
   transiciones/tempos/bloques, referencias, métricas de callback y propiedad/memoria.
   [Reporte](etapa-13-diagnosticos-clips.md), [contrato](../docs/launcher-diagnostics.md) y [protocolo](../docs/launcher-native-verification.md).
2. **13.4.b — Medición nativa, matriz completada y escucha pendiente:** matriz release en dispositivo identificado,
   reaperturas y escucha, registrando formato, carga, presupuesto y límites físicos.
   [Seis casos/reaperturas y límites](etapa-13-medicion-nativa-clips.md); falta observación humana de escucha.
3. **13.4.c — Entrega/CI verificadas, cierre pendiente de escucha:** artefactos y revisión exacta, CI correspondiente
   y cierre dentro del alcance medido, después de completar a/b.
   [CI Linux/Windows de ca37f74 y paquete verificado](etapa-13-entrega-ci.md); no se infiere escucha de las métricas.

## Forma de ejecución

Entregar incrementos revisables: contrato, implementación del motor,
integración y cierre. Cada incremento parte de dependencias técnicas verificadas
y conserva su propio reporte de aceptación. Por indicación del usuario, el
modelo/motor 14.1–14.2 avanzan mientras la observación auditiva de 13 sigue pendiente;
esto no cierra 13 ni permite atribuir su evidencia al arreglo. Las comprobaciones se eligen según lo que
cambia; los resultados locales y remotos siempre identifican su revisión.
No se estiman fechas antes de resolver las decisiones de contrato de cada etapa.
