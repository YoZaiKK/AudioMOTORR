# Etapas 17.1–17.4 — Posición y bucles de canciones

Base: `e1103f3`, árbol limpio. El roadmap no definía una etapa 17 después del
cierre local 16.4. Ante la petición de implementar las cuatro entregas siguientes,
se propuso navegación de canciones y se tomó esa propuesta como siguiente hito.
Después de anunciar el alcance, el usuario pidió consolidarlo en un commit y
desglosar lo siguiente. Esa aprobación no se interpreta como escucha.

1. **17.1:** contrato y modelo validado de bucle y posición musical.
2. **17.2:** seek/loop deterministas para piano/arreglo y automatización alineada.
3. **17.3:** sesiones/comandos observados, proyectos v6 y migraciones v1–v5.
4. **17.4:** editor, contratos de aceptación, documentación y capturas reales.

Alcance fijado en el [contrato](../docs/navigation-contract.md). No se cierran retrospectivamente los pendientes
de escucha o CI de otras etapas ni se atribuyen las pruebas de sonido anteriores
a fuentes modificadas. El loop es de ensayo; la exportación sigue siendo una
pasada de la canción completa. No se introduce grabación, MIDI ni plugins.

## Estado y verificación

Las cuatro entregas están implementadas y verificadas localmente. El modelo
valida rangos no vacíos, horizonte y longitud de la canción. El motor integra
seek/loop, conserva overshoot fraccional, reubica automatización y cursores,
descarta voces anteriores y aplica fades dentro de la mezcla. Source/FIFO
mantienen ownership fuera del render y payloads Copy. Un seek durante Play o
release puede ser aceptado en cola y rechazado al procesarse; el resultado
observado conserva su ID. La UI distingue ese resultado del recibo de cola.

- `npm run check` correcto: **2026-11-26 07:35:59–07:40:37 UTC**. Bindings,
  tipos, lint, **92 pruebas frontend**, formato/build, CLI, headless/workspace,
  IPC, adaptador nativo, gates, memoria y Clippy correctos.
- **Ocho contratos release de navegación** correctos: dominio (1), motor (3),
  aplicación/persistencia (3) y memoria (1). También pasan **13 contratos
  release de piano/automatización** y las otras **dos pruebas release de memoria**.
- Referencia independiente de senoide/curvas/fades y posición racional a
  8/48 kHz, mono/estéreo, BPM 95.5/127.25/300 y particiones 1/127/4096. PCM
  equivalente y sin pérdida de la primera nota tras una vuelta fraccional.
- Arreglo con eventos en el inicio del bucle, seek fuera de rejilla, tempo y
  Pause; overflow de vueltas atómico y múltiples vueltas entre frames a 1 Hz.
  Los contadores de dispositivo no se confunden con la posición musical.
- Adaptador nativo simulado: f32/i16/u16, mono/estéreo, scratch 1/127/512,
  curvas y loops activados/desactivados, comandos seek aplicados/rechazados.
  PCM, snapshots y medidores iguales al callback entero; sin memoria RT.
- El nuevo contrato de memoria comprueba loops, seek, tempo, controles y
  snapshots con cero asignaciones/liberaciones/bytes. El dueño libera los dos
  Boxes de piano/automatización fuera de procesamiento; Navigation es fijo.
- Proyecto v6 estricto, migración v1–v5 desactivada, campos duplicados/extra y
  rangos inválidos rechazados sin mutación. Exportación con loop habilitado y
  deshabilitado idéntica, una pasada y sin alterar el cursor en vivo.

## Correcciones encontradas durante la verificación

La primera pasada del check reveló un desbordamiento de pila al leer v6 desde
la CLI debug de Windows. Se eliminó una conversión intermedia grande y se
separó el despacho de deserialización: la función de selección ya no acumula
temporales de seis esquemas. Se conserva la segunda pasada tipada estricta y
la precisión JSON. Los contratos CLI reales de proyecto/exportación y escenas
v1/v6 pasan con la pila normal, sin elevar su tamaño ni omitir pruebas.

También se adaptó un fixture antiguo que retenía `loop_settings` al simular v1
y se corrigió una advertencia Clippy en el oracle nuevo. Las tres pasadas
fallidas del check se conservan en `target/stage17` junto a la final correcta.
Tras el check solo se ajustó CSS del panel; se recompiló y repitió la aceptación
completa para producir capturas correspondientes al build final.

## Aceptación desktop real

Tauri/WebView2 compilado: edición/validación de rango, apertura v5 sin
reescritura, guardado v6, traslado/reapertura, exportación y recibos observados.
Salida **Speakers (2- Realtek(R) Audio)**, WASAPI 48000 Hz estéreo f32.
Se comprobó seek detenido a 192 ticks, tres vueltas iniciales, rechazo de seek
durante Play, Pause con posición congelada mientras avanzaba el dispositivo,
seek pausado a 48 ticks sin voces/autoplay, tempo 95.5/resume, otra vuelta,
restauración a 127.25 y Stop/reset/cierre normal. Captura pausada con cuatro
vueltas observadas y posición 0.500 pulsos; sin errores JS.

[Capturas/metadatos](../docs/screenshots/stage17-navigation.json),
[ejemplo portable v6](../docs/examples/navigation-loop.json) y
[guía de uso](../howToRunThis/16-navegacion-y-bucles.md).
Las capturas finales completas tienen anchos 1000/360, sin overflow horizontal.

Exportaciones UI/IPC 256/127/4096 y CLI 127/4096 idénticas: **181301 frames**,
48 kHz estéreo float32, pico 0.11662468314170837. SHA-256
`db36fc9f08b15feef8e7d9927bb33b9f1ee8a1cd205b54e18ce33d76365d11c9`,
igual al caso de automatización anterior sin bucle de ensayo. Se verifican
proyectos v4/v5/v6 con la CLI release actual.

Esta aceptación nativa funcional usa la GUI debug; no proporciona una matriz
RT instrumentada de navegación ni confirma escucha. Esa medición y su paquete
portable corresponden a los [siguientes cuatro pasos 17.5.a–d](plan-etapa-17.md).

## Entrega local solicitada

Código, pruebas, documentación, capturas, ejemplo y
[manifiesto](evidencia-navegacion-17.1-17.4.json) incluidos en la revisión local
solicitada. La evidencia captura las fuentes anteriores al commit con base
`e1103f3`; el SHA de entrega es el commit que contiene este reporte. Artefactos
y logs permanecen en `target/stage17`. Se preservan los manifiestos históricos.
Sin dependencias nuevas, cambios en lockfiles, push ni CI remota atribuida.
