# Etapa 16.4 — Diagnósticos y aceptación de automatización

Base local: `c2cef17121ef0c808499654a8539076bfb0a7271`, árbol limpio al iniciar.
Se ejecutan los cuatro pasos del [plan](plan-siguientes-pasos.md): diagnósticos,
matriz nativa, aceptación/paquete y consolidación de entrega. Este incremento
verifica las curvas activas; la matriz del piano de 15.5 no se reutiliza como
medición de automatización.

| Paso   | Estado local                                                                                                                         |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------ |
| 16.4.a | Diagnósticos y contratos debug/release correctos; 72 casos offline verificados.                                                      |
| 16.4.b | Nueve casos y nueve reaperturas Realtek/WASAPI con curvas activas correctos. Escucha solicitada, sin respuesta explícita registrada. |
| 16.4.c | GUI real, exports y ZIP extraído con GUI/CLI verificados; capturas nuevas a 1000/360.                                                |
| 16.4.d | Documentación/evidencia, gates CI y revisión local de entrega; cierre formal pendiente de escucha y CI del SHA publicado.            |

## Implementación — 16.4.a

- `automation-bench`: release offline, 36 casos por layout por defecto; curvas
  lineales/hold y carga de ocho curvas × 32 puntos, tres BPM y cuatro bloques.
  Notas densas por defecto; Empty/Beat y BPM 20 siguen disponibles explícitamente.
- Referencia analítica del instrumento/envolventes/voces compartida con el
  diagnóstico del piano; coeficientes calculados con un escaneo independiente
  y reloj racional. Compara cada muestra, reloj, contadores, final y valores.
  Canal 3 muteado y panorama mono ignorado; identidades inversas al tiempo.
- `automation-native-check`: dispositivo exacto sin fallback, curvas activas,
  controles/tempo/final/Stop y reapertura Beat con lifecycle completo. Observa
  coeficientes contra la referencia, ambos relojes y prioridad de mute.
- Gates de perfil/feature y opciones estrictas antes de abrir audio. Ningún
  WAV requerido. Sin nuevas dependencias ni cambios en lockfiles.
- Pruebas del oracle y del runner manual para todas las curvas, notas y
  layouts; CI Linux/Windows incorpora los contratos release de automatización
  y memoria mediante un comando único reproducible.

El [protocolo](../docs/automation-diagnostics.md) fija fixtures, tolerancias,
timing, ownership y límites. La comparación y el snapshot no se cronometran,
pero están dentro del contador de memoria del benchmark. El dueño libera los
dos Boxes después del procesamiento. No se cambia el evaluador del motor,
el formato v5 ni el editor de 16.3.

## Verificación y medición — 16.4.a–b

`npm run check` correcto, 2026-11-26 **03:03:10–03:05:39 UTC** (25 de noviembre
en México): bindings, tipos, lint, **86 frontend**, formato/build, walkthrough CLI,
contratos headless/workspace/IPC, adaptador nativo, gates, memoria y Clippy.
**32 pruebas unitarias CLI release** correctas. El comando de CI nuevo ejecutó
**seis pruebas release**: cuatro de diagnóstico/runner, memoria e integración CLI.
La compilación RT release y la GUI debug empaquetada terminaron correctamente;
después no se modificaron fuentes de aplicación/diagnóstico.

Matriz offline: **72 casos** (mono/estéreo × curvas lineal/hold/dense × BPM
95.5/127.25/300 × bloques 1/127/256/4096), todos correctos, incluidas referencia
PCM/fase/final y memoria. El máximo de carga offline no es una medición CPAL.

Matriz física: nueve casos dense y nueve reaperturas Beat, todas con curvas
activas y lifecycle completo. Salida **Speakers (2- Realtek(R) Audio)**,
`wasapi:{0.0.0.00000000}.{7ca1b2e0-ec85-4d31-bc07-f036d5ce34a3}`,
**WASAPI, 48000 Hz, estéreo f32**. Windows 11 Pro 10.0.26200 x64, i7-1185G7;
Realtek Audio 6.0.9954.2, fecha 2026-02-11. Inventario/driver consultados de nuevo.
Final de la matriz: **2026-11-26 03:08:49 UTC**.

Las **18 sesiones** suman **3925 callbacks / 1894368 frames medidos**,
callbacks observados 480–1056 frames. Máximos **0.6063 ms / 6.063 %** de carga;
mayor límite superior p99 por histograma 524287 ns. Cero asignaciones,
liberaciones/bytes, no finitos y plazos excedidos. Señal positiva finita en las
18 sesiones. Relojes, coeficientes independientes, canal muteado, pausa/tempo,
final/colas y Stop/reset verificados. Incluye calentamiento detenido/controles,
con posible retraso de snapshot. Se conservan todos los logs/máximos sin repetir
casos para elegir resultados más favorables. No hubo fallos de matriz.

Se solicitó escucha mientras la matriz estaba reproduciendo. Sin una respuesta
explícita registrada, ese criterio permanece pendiente.

## Aceptación y paquete — 16.4.c

WebView2 real comprobó crear/mover/eliminar/recrear puntos, duplicados bloqueados,
hold/lineal y activación; apertura v4 sin reescritura, guardado v5, traslado y
reapertura. Los contratos de persistencia/migración anteriores siguen pasando.
Capturas completas a 1000/360, sin desbordamiento horizontal ni errores JS.
Durante esta aceptación visual el audio permaneció sin inicializar.

Exportaciones UI/IPC 256/127/4096 y CLI extraída 127/4096 idénticas: **181301
frames**, 48 kHz estéreo float32, pico 0.11662468314170837, SHA-256
`db36fc9f08b15feef8e7d9927bb33b9f1ee8a1cd205b54e18ce33d76365d11c9`.
Desactivar curvas cambia el PCM y recupera el hash del piano sin automatización
de la etapa anterior. [Capturas/metadatos](../docs/screenshots/stage16_4-automation.json).

Paquete local: `target/stage16_4/AudioMOTORR-automation-preview-win-x64.zip`,
**5789286 bytes**, SHA-256
`e73316cd9381f589dee71b3249ca89194e5a8e8dd874761d573631e6c2eb4369`.
GUI debug empaquetada, CLI RT release medida, ejemplos v4/v5 sin assets, imágenes,
instrucciones/protocolo, métricas y hashes. Diez archivos verificados tras extraer
en una ruta con espacios; proyectos/exports CLI correctos. La GUI extraída abrió
su frontend y proyecto v5, mostró curvas y cerró normalmente. Requiere WebView2;
es un preview local, sin instalador ni publicación remota.

## Trazabilidad y cierre — 16.4.d

La primera ejecución de check detectó dos advertencias Clippy en el diagnóstico
nuevo; fueron corregidas antes de congelar el binario. Sus logs se conservan
junto a la ejecución final, sin ocultar el resultado inicial.

Fuentes/configuración, comandos, fechas, logs, binario de medición, inventario,
controlador, matrices, capturas y paquete se registran en el manifiesto de esta
etapa. Los manifiestos históricos de 15/16.3 se conservan como evidencia de sus
propias revisiones. No se atribuye CI anterior a estas fuentes.

[Manifiesto verificable](evidencia-automatizacion-16.4.json). Logs y artefactos
locales permanecen en `target/stage16_4`. La evidencia captura el árbol anterior
al commit de entrega; su base es `c2cef17` y las huellas identifican las fuentes
medidas. El SHA de entrega se obtiene del commit que contiene este reporte.

La revisión local de entrega forma parte de este incremento. Publicar y
verificar CI remota del SHA exacto queda separado hasta que se publique. Las
escuchas de clips/arreglo/piano conservan su estado anterior; una observación
de automatización no las cierra. El cierre formal requiere su propia escucha
explícita y CI, y no se infiere de picos ni de aprobación general del trabajo.

No se afirma loopback acústico, latencia extremo a extremo, unplug/estrés
prolongado ni hardware Linux/macOS. No se agregan seeking, bucles, MIDI externo,
grabación ni plugins. Después de 16.4 habrá que definir el siguiente hito de
producto; no existe una etapa 17 acordada.
