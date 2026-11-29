# Cómo ejecutar y comprobar AudioMOTORR

[Entradas y grabación](19-entradas-y-grabacion.md): MIDI en vivo, tomas revisables
del piano y captura de audio WAV. Incluye controles, comandos y fixture sin hardware.

Actualización de intercambio de notas: [exportar el piano a MIDI](18-exportacion-midi.md),
con ejemplo de reimportación que conserva pistas vacías y silencio final.

Estado actual 2026-11-16: sampler de 16 slots/voces, mezcla de cuatro canales,
patrón 4 × 16 y editor/lanzador de clips y escenas implementados. Los proyectos
v2 guardan assets portátiles y exportan WAV con colas; migración v1 explícita.
Etapas 1–12 cerradas dentro de sus reportes; 13.3.e aceptada localmente y
13.4.a implementa diagnósticos. La matriz física 13.4.b y la entrega/CI 13.4.c
ya están verificadas; falta confirmar escucha para cerrar la etapa 13. Ver [clips/escenas](10-clips-escenas.md),
[proyectos](09-proyectos.md) y [diagnósticos del launcher](11-diagnosticos-clips.md).
Ver [paquete local, ejemplo portátil y CI](12-entrega-preview.md).
El historial fechado siguiente conserva alcances anteriores.

Actualización 2026-11-10: 9.3.a fija el
[contrato de carga WAV](../docs/sample-loading-contract.md) y los presupuestos;
9.3.b ya carga un recurso individual desde Rust con preflight/decodificación
acotados y cancelación. 9.3.c prepara bancos con permiso compartido y presupuesto
agregado; 9.3.d verifica fallos/cancelación y cierre entre hilos.
9.3.e ya verifica fixtures WAV → banco → Sampler offline y 9.3.f cierra
preparación localmente. 9.4.a integra sampler en AudioEngine, verificado offline.
9.4.b conecta sesiones/outcomes y 9.4.c añade Application, DTO/IPC y UI de sampler,
con carga/cancelación en worker y pruebas mock. 9.4.d cierra la integración
local y corrige recuperación de dispositivos/polls solapados. 9.5.a implementa
diagnósticos sampler y benchmark sin CPAL. 9.5.b registra seis casos nativos
Realtek/WASAPI correctos; quedan confirmación de escucha y consolidación 9.5.c. Ver
[reporte actual](../progress/etapa-9-medicion-nativa.md) y
[guía del sampler](06-sampler.md). Los probes nativos no sustituyen confirmación humana o loopback.

Guía en español para la app actual: silencio, senoide nativa explícita con rampas,
sampler WAV one-shot, transporte, servicio de audio y exportación de senoide WAV offline. Los comandos se ejecutan
desde la raíz del repositorio en PowerShell.
El README principal se mantiene en inglés.

| Quiero…                                             | Guía                                              |
| --------------------------------------------------- | ------------------------------------------------- |
| Preparar Windows y las herramientas                 | [Preparación](01-preparacion.md)                  |
| Recorrer los controles con capturas                 | [Walkthrough de la interfaz](02-interfaz.md)      |
| Procesar frames sin dispositivo o probar audio real | [CLI](03-cli.md)                                  |
| Ejecutar tests, bindings y comprobaciones           | [Pruebas](04-pruebas.md)                          |
| Resolver errores del entorno                        | [Problemas conocidos](05-problemas.md)            |
| Editar y lanzar clips/escenas                       | [Launcher](10-clips-escenas.md)                   |
| Guardar, abrir y exportar WAV                       | [Proyectos](09-proyectos.md)                      |
| Verificar transiciones y preparar medición nativa   | [Diagnósticos de clips](11-diagnosticos-clips.md) |

Ruta rápida:

```powershell
npm ci
npm run doctor
node howToRunThis/run-cli-cases.mjs
npm run desktop:dev
```

Inicializar audio abre una salida; Play inicia el transporte. **Silencio es la
fuente predeterminada**. Seleccionar Senoide antes de inicializar permite reproducir
un tono, ajustar frecuencia y aplicar volumen con rampas de 5 ms. Ver
[walkthrough](02-interfaz.md). El [sampler](06-sampler.md) permite cargar un banco
y dispararlo explícitamente. El [secuenciador](08-secuenciador.md) reproduce un patrón
en memoria al inicializarlo y dar Play. Guardar/abrir proyectos y exportar beats
siguen pendientes; la CLI permite exportar una senoide offline: [export-wav](03-cli.md).

Los [casos JSON](test-files/cli-cases.json) son datos para el ejecutor de pruebas,
no proyectos que la aplicación pueda importar. La [salida de referencia](test-files/expected-output.txt)
es ilustrativa; el ejecutor imprime los resultados reales de cada ejecución.

Las siete capturas del recorrido histórico son de WebView2 real y un dispositivo real. Sus fechas y
configuración están en [metadata.json](screenshots/metadata.json). Los contadores
varían entre ejecuciones; las capturas no demuestran continuidad audible ni ausencia
de dropouts. Linux nativo/macOS siguen sin verificación; Ubuntu headless dispone
de evidencia remota de la base publicada, indicada más abajo.

Estado y evidencia de etapa 5: [registro de progreso](../progress/detalles.md).

La etapa 6 añade documentación técnica en inglés: [arquitectura](../docs/architecture.md),
[contrato de tiempo real](../docs/realtime-contract.md), [decisiones](../docs/adr/0001-core-and-desktop-boundaries.md),
[desarrollo y CI](../docs/development.md) y [roadmap](../docs/roadmap.md).
Ver [cierre de etapa 6](../progress/cierre-etapa-6.md) para la auditoría final y
los resultados locales, y [continuidad actual](../progress/continuidad-etapa-6.md)
para el relevo. Workflow validado localmente no significa CI remota satisfactoria;
consultar los [resultados de Actions](https://github.com/YoZaiKK/AudioMOTORR/actions/workflows/ci.yml)
de la revisión publicada.

Plan vigente (actualizado 2026-11-08): [etapas 7–13](../progress/plan-etapas-7-13.md).
La etapa 7 está cerrada: oscilador y exportación CLI publicados en c6cf627,
con CI Linux/Windows correcta. Ver [cierre](../progress/cierre-etapa-7.md).
Los smoke ordinarios conservan silencio; export-wav escribe señal a archivo. La
[evidencia del incremento](../progress/etapa-7-oscilador.md) confirma la base CI
en Ubuntu headless y Windows desktop, sin validar Linux nativo/macOS.
Esta guía describe las funciones implementadas; sus nueve fixtures Node siguen
siendo de silencio y los tests Rust cubren WAV. Ver [reporte WAV](../progress/etapa-7-exportacion.md).
Etapa 8 completada: reproducción nativa, rampas y mediciones release publicadas en
1e6bca8, con CI Linux/Windows correcta para ese SHA en run 42524752652.
Ver [reporte de etapa 8](../progress/etapa-8.md) y
[contrato técnico](../docs/native-audition.md), con estado de CI y límites explícitos.

Etapa 9 completada dentro de su alcance: banco de 16 slots y 16 voces, carga WAV,
sesiones de audio y controles desktop; ver [guía del sampler](06-sampler.md).
El [cierre de etapa 9](../progress/cierre-etapa-9.md) registra mediciones nativas,
audibilidad confirmada por el usuario y
[CI Linux/Windows de 4dc2c6c](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/42896571891).
La CI no abre hardware; la escucha corresponde a las repeticiones locales.
El [núcleo de mezcla 10.2](../progress/etapa-10-mezclador-motor.md) ya está implementado
como API de biblioteca. El [servicio 10.3.a](../progress/etapa-10-sesiones-mezclador.md)
ya ofrece sesiones mezcladas y controles desde Rust. La
[aplicación 10.3.b](../progress/etapa-10-aplicacion-mezclador.md) ya coordina
documento/aceptación/estado aplicado; el desktop 10.3.c añade cuatro tiras,
rutas y niveles. La aceptación integrada 10.3.d está completada; sigue
[etapa 10 cerrada](../progress/cierre-etapa-10.md) con mediciones, escucha y CI propias,
conforme al [contrato](../docs/mixer-contract.md). Ese incremento de mezcla no incluía proyectos ni patrones; ahora están implementados
en etapas 11/12, junto con clips/escenas en 13.3.

Guía nueva: [mezclador de cuatro canales](07-mezclador.md), selección/rutas,
recibos y niveles observados en la sesión mezclada explícita.
