# Etapas 15.5 y 16.1–16.3 — Piano verificado y automatización

Inicio: 2026-11-25 (México). Base Git `29df030` con la implementación 15.1–15.4
sin commit, conservada. Antes de modificarla se verificaron sus 218 entradas de
fuentes/configuración y artefactos contra el manifiesto de 15. No se reemplazan
los manifiestos históricos para atribuirles resultados nuevos.

El usuario pidió las cuatro entregas siguientes. Se desglosan en 15.5 diagnósticos/
aceptación del piano, 16.1 contrato/modelo de curvas, 16.2 reproducción y 16.3
persistencia/editor/integración. La escucha y CI de entrega se registran por
separado, sin inferirlas de aprobación general o de métricas.

| Entrega | Implementación                                                                                                                                                                  |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 15.5    | Diagnósticos y entrega local verificados: 72 casos offline, nueve casos físicos y nueve reaperturas, ZIP extraído y GUI/CLI comprobadas. Cierre formal pendiente de escucha/CI. |
| 16.1    | Ocho curvas de volumen relativo/panorama, 32 puntos por curva, identidades, valores/tiempos validados y segmentos lineales/escalonados.                                         |
| 16.2    | Copia instalada fuera del procesamiento, cursores monotónicos, evaluación por frame y reloj exacto, pausa/tempo/Stop/final, mezcla y exportación compartidas.                   |
| 16.3    | JSON v5 estricto, migración v1–v4, sesiones mezcladas, IPC/ACL, editor/gráfico y posición/coefs observados.                                                                     |

El volumen automatizado multiplica el nivel base, mute conserva prioridad y
panorama reemplaza el manual al tener puntos activos. Curvas vacías/desactivadas
conservan la ruta anterior. Arreglo/piano congelan las curvas al final; patrones/
launcher no reinician la curva en cada repetición/lanzamiento. La automatización
no se edita con audio abierto ni usa temporizadores de UI para programar audio.

[Contrato](../docs/automation-contract.md), [guía](../howToRunThis/15-automatizacion.md)
y [protocolo del piano](../docs/piano-diagnostics.md).

## Verificación

- `npm run check`: correcto, 2026-11-26 00:45:19–00:50:03 UTC (25 de noviembre
  en México). Bindings, tipos, lint, frontend, formato, build, CLI, headless,
  workspace, adaptador nativo, gates, memoria y clippy correctos.
- **86 frontend** correctos; dominio, PCM independiente lineal/hold, mono/estéreo,
  BPM 20/127.25/300 y bloques 1/127/4096; pausa/tempo/Stop/final e identidad.
- **13 contratos de motor/aplicación en release**, dos pruebas release de memoria
  y **28 pruebas CLI release** correctos. Comparación independiente de PCM,
  envolventes, polifonía y contadores del piano. Procesamiento sin asignaciones/
  liberaciones; destrucción de los uno/dos Boxes en el dueño fuera del render.
- Adaptador nativo simulado con curvas activas: f32/i16/u16, mono/estéreo y
  scratch de 1/127/512 frames; PCM/controles/telemetría iguales al callback entero,
  sin memoria de procesamiento. No equivale a medición física de automatización.
- IPC real con runtime Tauri mock: migración v4/v5, edición/errores sin mutación,
  guardado/traslado/reapertura, sesiones manuales y exportación independiente.
- Build Tauri debug con frontend empaquetado correcto, después de las pruebas.
  WebView2 real: crear/mover/eliminar/recrear puntos, hold/lineal, activar,
  guardar v5, trasladar, reabrir y exportar. Capturas completas a 1000/360 sin
  desbordamiento horizontal; sin inicializar audio en la captura.

Exportaciones UI/IPC 256/127/4096 idénticas: **181061 frames musicales + 240 de
cola**, siete notas, 48 kHz estéreo float32. Desactivar curvas produce PCM
diferente y recupera exactamente el WAV previo del piano sin automatización.
SHA-256 con curvas: `db36fc9f08b15feef8e7d9927bb33b9f1ee8a1cd205b54e18ce33d76365d11c9`.
[Capturas y metadatos](../docs/screenshots/stage16-automation.json) y
[ejemplo portable v5](../docs/examples/automation-piano.json).

## Medición física del piano — 15.5

**72 casos offline**: ambas salidas mono/estéreo, Empty/Beat/Dense, BPM
95.5/127.25/300 y bloques 1/127/256/4096, todos correctos. Referencia construida
fuera de timing; cada muestra/counter/fin coincide, procesamiento sin memoria
y liberación del único Box después. Las cargas offline no son plazos CPAL.

Matriz física: tres workloads × tres BPM, **nueve casos y nueve reaperturas**,
todos exit 0, WASAPI 48000 Hz estéreo f32 en Speakers (2- Realtek(R) Audio), ID
`wasapi:{0.0.0.00000000}.{7ca1b2e0-ec85-4d31-bc07-f036d5ce34a3}`.
Windows 11 Pro 10.0.26200 x64, i7-1185G7, Realtek Audio 6.0.9954.2 del
2026-02-11; inventario/configuración/controlador registrados de nuevo.

Las **18 sesiones** acumulan **2609 callbacks / 1262688 frames medidos**,
tamaños observados 480–1056. Máximos de procesamiento **0.4513 ms / 4.513 %**;
mayor límite superior p99 por histograma 524287 ns. Cero asignaciones,
liberaciones/bytes, no finitos y plazos excedidos. Se conservan todos los logs
y máximos sin repetirlos para seleccionar una medición más favorable.

Se verificaron inicio detenido, Play y fase racional, Pause congelada, cambios
de tempo/gain pausados, final/colas, contadores independientes, Stop/silencio,
cierre y reapertura sin intención previa. El primer Empty debe permanecer
silencioso; la reapertura instala Beat para verificar señal positiva. Métricas
incluyen calentamiento detenido y controles, con posible retraso de snapshot.
Las curvas estaban desactivadas: esta matriz no mide automatización física.

Se solicitó escucha durante la matriz. No hay respuesta explícita registrada;
permanece pendiente. No se infiere audibilidad de picos/contadores ni se afirma
loopback, latencia extremo a extremo, estrés/unplug o hardware Linux/macOS.

## Entrega local y trazabilidad

`target/stage16/AudioMOTORR-automation-preview-win-x64.zip`: **5756744 bytes**, SHA-256
`55aca88deb703ef1e05f44df0feed3e86999e1d453f6c596808a40a9f8df17dc`.
Incluye GUI debug empaquetada, CLI release RT, ejemplos v4/v5 sin WAV, imágenes,
instrucciones, métricas y hashes. Requiere WebView2; no es instalador/publicación.

Extraído en una ruta con espacios: nueve archivos/hashes correctos, ambos
proyectos validados y exportaciones CLI 127/4096 idénticas a la GUI. La GUI
extraída también se abrió, cargó su frontend empaquetado, abrió el ejemplo v5
y mostró curvas sin abrir audio; cierre normal.

[Manifiesto de evidencia](evidencia-15.5-16.3.json): fuentes/configuración/pruebas,
comandos/checks, binario congelado de medición, inventario/driver, logs, matrices,
capturas y paquete. Artefactos/logs: `target/stage16`. El código usado para
medición, pruebas y build conserva sus hashes; después solo se consolidó
documentación/evidencia. No se atribuye una CI histórica a esta revisión.

No se agregan dependencias ni se alteran lockfiles. No se hace commit ni push.
La siguiente entrega 16.4 ampliará diagnósticos físicos y aceptación de
automatización; los resultados de piano sin curvas no sustituyen esa medición.
Siguen pendientes por separado escucha/CI históricos de 13/14 y el cierre
formal de 15.5. No se añade MIDI externo, grabación, plugins o seeking.
