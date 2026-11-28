# Plan de navegación — etapas 17.1–17.5

La implementación 17.1–17.4 incorpora bucles de ensayo y movimiento de posición
en canciones de piano y arreglos. El [reporte](etapas-17.1-17.4.md) registra su
verificación local; el [contrato](../docs/navigation-contract.md) fija el alcance.
El usuario pidió consolidar esta entrega en un commit y desglosar lo siguiente.

## Cuatro pasos ejecutados localmente: 17.5.a–d

| Paso                          | Trabajo                                                                                                                                                                   | Criterio de salida                                                                                                                                               |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 17.5.a — Diagnósticos propios | Añadir benchmark y runner nativo dedicados a seek/loops: piano y arreglo, rangos no alineados a compás, BPM fraccional y automatización activa.                           | Referencia independiente de PCM/eventos/fase/fades, equivalencia entre particiones, memoria release y protocolo reproducible.                                    |
| 17.5.b — Matriz física        | Medir los rangos en salida/configuración identificadas; incluir pausa, cambios de tempo, seek aceptado/rechazado, Stop y reapertura. Solicitar escucha durante la sesión. | Logs con hashes de binario/fuentes, métricas RT y feedback explícito o pendiente documentado. La aceptación GUI de 17.4 no equivale a esta matriz instrumentada. |
| 17.5.c — Paquete portable     | Actualizar GUI/CLI compiladas y ejemplos v6, instrucciones, capturas y checksums con la revisión final. Extraer en una ruta con espacios.                                 | GUI y CLI extraídas operativas, proyectos anteriores/v6 y exportación de una pasada comprobados, hashes consistentes.                                            |
| 17.5.d — Entrega y cierre     | Consolidar evidencia final, crear la revisión de entrega y, cuando se publique, verificar CI Linux/Windows de ese SHA exacto.                                             | Cierre basado en resultados propios de navegación, conservando pendientes de escucha/publicación hasta tener evidencia.                                          |

Los cuatro pasos tienen **implementación y evidencia local** en el
[reporte 17.5](etapa-17.5-navegacion.md). El cierre formal continúa pendiente de
escucha explícita y CI Linux/Windows del SHA publicado. La tabla conserva el
alcance acordado; no atribuye resultados remotos a la revisión local.
Los tests de dominio/motor/servicio/IPC/UI, la prueba del adaptador nativo y la
aceptación desktop de 17.4 constituyen su base. El ciclo de exportación ignora
los bucles de ensayo para generar la canción completa una sola vez.

Después de 17.5 el usuario autorizó la [importación de archivos MIDI 18.1–18.4](plan-etapa-18.md),
cuyo reporte registra implementación y publicación. No se considera implementado MIDI en vivo, grabación,
time-stretching ni hosting de plugins. Los pendientes anteriores de escucha/CI
se mantienen separados y no se cierran por una aprobación general del trabajo.
