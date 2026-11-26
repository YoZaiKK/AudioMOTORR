# Etapa 17.5 — Diagnósticos y entrega de navegación

Base local: `eaf5c5757f07f2a552a0e16f8fec82a9450b938f`, árbol limpio al iniciar.
Se ejecutaron los cuatro pasos del [plan](plan-etapa-17.md), con evidencia propia
de bucles y movimientos de posición para piano y arreglo. La implementación
17.1–17.4 y los manifiestos históricos se conservan sin reescribir sus resultados.

| Paso   | Resultado local                                                                                                                   |
| ------ | --------------------------------------------------------------------------------------------------------------------------------- |
| 17.5.a | Benchmark/oracle y runner nativo dedicados; contratos debug/release correctos.                                                    |
| 17.5.b | 144 casos offline, 18 casos físicos y 18 reaperturas completos y correctos. Escucha solicitada, pendiente de respuesta explícita. |
| 17.5.c | GUI real, exportaciones y ZIP extraído con GUI/CLI verificados; capturas actuales a 1000/360.                                     |
| 17.5.d | Documentación, evidencia, gates CI y revisión local de entrega. Cierre formal pendiente de escucha y CI del SHA publicado.        |

## Diagnósticos — 17.5.a

- `navigation-bench`: piano y arreglo, rangos [0,96), [13,157) y [97,103)
  ticks, BPM 95.5/127.25/300, bloques 1/127/256/4096 y mono/estéreo.
- Referencia independiente: pool de 16 voces, eventos ordenados, senoide o PCM
  conocido, envolventes, fades, reloj racional y escaneo de curvas linear/hold.
  Conserva el exceso fraccional de cada vuelta y los eventos desde el inicio
  del rango. No usa el planificador ni el evaluador del motor para construir PCM.
- Compara cada muestra (tolerancia absoluta 5e-7), eventos intentados/iniciados/
  pool lleno, fase y vueltas exactas y reloj de automatización alineado.
  Ocho curvas activas de cuatro puntos cada una, identidades inversas y canal 3
  muteado. El intervalo corto no contiene note-on tras la entrada: su silencio
  esperado debe conservar el reloj y las vueltas.
- Cero asignaciones, liberaciones y bytes durante procesamiento/comparación/
  snapshots. El dueño libera dos Boxes en piano y cinco en arreglo fuera del
  procesamiento. Solo render se cronometra; setup, referencia y warmup quedan fuera.
- `navigation-native-check`: dispositivo/configuración explícitos; compara
  fase, intentos de notas y coeficientes contra la referencia. Comprueba Play,
  seek rechazado con su ID, Pause congelada, seek al fin inclusivo y a cero sin
  autoplay, tempo/gain pausados, resume con nuevas vueltas, Stop/reset y silencio.
  Cierra, prepara y repite el ciclo completo en una sesión nueva sin intención vieja.
- Opciones estrictas y gates de perfil/feature antes de I/O. Arreglo nativo
  requiere cuatro WAV preparados; piano no requiere assets. Sin dependencias
  nuevas, cambios de lockfiles ni modificaciones al motor, modelo, servicio o UI.

El [protocolo reproducible](../docs/navigation-diagnostics.md) detalla comandos,
fixtures, memoria, timing, límites de observación y alcance de la referencia nativa.

## Verificación y matriz física — 17.5.a–b

`npm run check` correcto: **2026-11-26 17:14:43–17:17:33 UTC**. Bindings,
tipos, lint, **92 tests frontend**, formato/build, CLI, headless/workspace/IPC,
adaptador nativo, gates, memoria y Clippy correctos. También pasó Clippy con
`rt-diagnostics --all-targets -- -D warnings`.

**36 pruebas unitarias CLI release**, **cinco tests del comando CI nuevo**
(cuatro unitarios del diagnóstico/runner y una integración CLI) y los **ocho
contratos release de navegación/memoria** correctos. Los cuatro unitarios nuevos
están incluidos en los 36, no son conjuntos independientes. El runner manual
cubre ambos sources, tres rangos, mono/estéreo y reapertura; el oracle unitario
cubre 8 kHz y la matriz offline 48 kHz. Los gates release se agregaron a ambas
tareas CI, Linux y Windows; no se atribuye ejecución hosted a estos cambios.

Se compilaron la CLI RT release y la GUI debug con frontend incorporado. Después
no se modificaron fuentes de aplicación/diagnóstico. La CLI medida quedó
congelada en `target/stage17_5/daw-cli-rt.exe` y es la incluida en el paquete.

**144 casos offline correctos:** dos sources × tres rangos × tres tempos ×
cuatro bloques × dos layouts, dos segundos por caso. Todos pasan PCM/eventos/
fase/vueltas/memoria. Los máximos offline, incluidos los de bloques de un frame,
se conservan en el manifiesto; no representan plazos del callback CPAL.

**18 casos físicos y 18 reaperturas:** piano/arreglo × tres rangos × tres
tempos, cada reapertura repite el lifecycle completo. Salida
**Speakers (2- Realtek(R) Audio)**,
`wasapi:{0.0.0.00000000}.{7ca1b2e0-ec85-4d31-bc07-f036d5ce34a3}`,
**WASAPI, 48000 Hz, estéreo f32**. Windows 11 Pro 10.0.26200 x64,
i7-1185G7; Realtek Audio 6.0.9954.2, fecha 2026-02-11. Se consultaron de nuevo
inventario, sistema y controlador. Final de matriz: **17:26:52 UTC**.

Las **36 sesiones** suman **11235 callbacks / 5413536 frames medidos**, con
callbacks de **480–1056 frames**. Máximos: **1.5794 ms / 15.794 %** de carga;
mayor límite superior p99 por histograma **1048575 ns**. Cero asignaciones,
liberaciones/bytes, muestras no finitas y plazos excedidos. Señal positiva finita
acumulada en todas las sesiones. Incluye warmup detenido y controles; las métricas
pueden quedar un callback detrás. Se conservan logs y máximos de todos los casos,
sin repetir para elegir tiempos más favorables. No hubo fallos de matriz.

Se solicitó escucha durante esta reproducción identificada. Sin respuesta
explícita registrada, queda pendiente. Contadores, capturas o una aprobación
general no verifican continuidad acústica, loopback ni latencia extremo a extremo.
No se midieron otros dispositivos/plataformas físicos, unplug o estrés prolongado.

## Aceptación y paquete — 17.5.c

Tauri/WebView2 real comprobó edición y validación de marcadores, apertura v5 sin
reescritura, guardado v6, traslado/reapertura y exportaciones. En audio nativo:
seek detenido a 192 ticks, tres vueltas, rechazo durante Play, Pause congelada,
seek pausado a 48 ticks, tempo 95.5/resume, otra vuelta, restauración 127.25 y
Stop/reset/cierre normal. Captura pausada en **0.500 pulsos / cuatro vueltas**.
El documento guardado queda limpio. Sin errores JS ni desbordamiento horizontal.

[Capturas actuales y metadatos](../docs/screenshots/stage17_5-navigation.json),
[imagen 1000](../docs/screenshots/stage17_5-navigation-1000.png),
[imagen 360](../docs/screenshots/stage17_5-navigation-360.png) y
[ejemplo portable v6](../docs/examples/navigation-loop.json). El README muestra
estas capturas reales; las imágenes históricas permanecen disponibles.

Exports UI/IPC 256/127/4096 y CLI extraída 127/4096 idénticos: **181301 frames**,
48 kHz estéreo float32, pico **0.11662468314170837**, SHA-256
`db36fc9f08b15feef8e7d9927bb33b9f1ee8a1cd205b54e18ce33d76365d11c9`.
Se mantiene la canción completa en una pasada, independiente del bucle de ensayo.

ZIP local: `target/stage17_5/AudioMOTORR-navigation-preview-win-x64.zip`,
**6060383 bytes**, SHA-256
`d7b86664e02c053e11ba31ddb99e5852efa55389f1fb192a0f6b615929fbc440`.
Contiene GUI debug, CLI RT release medida, ejemplos v4/v5/v6 de piano y un arreglo
v6 con bucle [13,157), curvas y cuatro WAV relativos, imágenes, instrucciones,
protocolo, métricas y SHA256SUMS. **17 archivos verificados** tras extraer en una
ruta con espacios. Los cuatro proyectos pasan `project-check`; el arreglo exporta
PCM idéntico en bloques 127/4096. La GUI extraída abre su frontend y ejemplo v6,
muestra bucle/curvas y cierra normalmente, sin inicializar audio. Requiere
WebView2; preview local, sin instalador ni publicación remota.

## Trazabilidad y siguiente paso — 17.5.d

El [manifiesto](evidencia-navegacion-17.5.json) registra hashes de fuentes,
binarios, logs, dispositivo/driver, assets, capturas, paquete y comandos de
aceptación. Los hashes de fuentes se comprobaron otra vez contra las matrices;
los manifiestos anteriores conservan su revisión original. El commit que contiene
este reporte consolida la entrega local. No se hizo push ni se consultó CI remota.

Los cuatro pasos quedan implementados y verificados **localmente**. Para el
cierre formal faltan escucha explícita y publicación/verificación de CI Linux y
Windows del SHA exacto. Después hay que acordar el siguiente hito de producto;
importación MIDI es una posibilidad, todavía sin alcance aprobado. Grabación,
MIDI externo, time-stretching y hosting de plugins siguen sin implementarse.
