# Etapa 14 — Arreglo de clips en línea de tiempo

**Actualización de continuidad:** 15.1–15.4 del desglose inferior ya están
implementadas localmente; ver [piano roll](etapa-15-piano-roll.md). Sigue 15.5;
los pendientes de cierre de 14 no se atribuyen a esta implementación. El
desglose inicial se conserva como historial del plan.

Fecha: 2026-11-16 (México). Base revisada: `f5f7ded`; árbol limpio al iniciar.
El usuario volvió a pedir continuar con la siguiente etapa. Se avanza con el
siguiente hito del roadmap, timeline, conservando **la escucha de 13.4.b pendiente**
y la etapa 13 formalmente abierta. No se interpreta «Vale» como una audición ni
se vuelve a detener el desarrollo por esa observación.

## Secuencia y aceptación

| Paso   | Entrega                                                     | Estado / aceptación                                                                                                                                                                                                      |
| ------ | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 14.1   | Contrato y modelo de arreglo independiente en `daw-domain`. | Implementado localmente: cuatro filas, 32 regiones por fila, hasta 4096 compases, referencias a clips y snapshots propios; pruebas de límites, solapamientos, huecos y contenido. [Reporte](etapa-14-modelo-arreglo.md). |
| 14.2   | Reproducción determinista en daw-engine.                    | Implementada localmente: fin exclusivo/colas, transporte y tempo, observaciones, 160 variantes de referencia PCM/eventos, límites/overflow y memoria. [Reporte](etapa-14-arreglo-motor.md).                              |
| 14.3.a | Sesiones y coordinación de aplicación.                      | Implementada localmente: inicializadores manual/nativo, observación Copy, propiedad/cierre/reapertura, FIFO y contexto transitorio de aplicación. [Reporte](etapa-14-sesiones-aplicacion.md).                            |
| 14.3.b | Proyecto versionado y exportación de arreglo.               | Implementada: JSON v3 estricto, migración v1/v2, referencias protegidas, copia/traslado de assets y exportación de duración completa cut/finish.                                                                         |
| 14.3.c | Editor desktop y posición observada.                        | Implementada: cuatro pistas, crear/mover/redimensionar/eliminar, validación, IPC/DTO/ACL, modo de proyecto y posición/final observados.                                                                                  |
| 14.3.d | Aceptación integrada.                                       | Aceptada localmente: IPC/WAV, traslado/reapertura, referencia PCM independiente, 77 frontend, check/build y flujo WebView2 real con exportaciones idénticas.                                                             |
| 14.4   | Diagnósticos, medición nativa y entrega.                    | Implementada y medida localmente: 72 casos offline y 12 sesiones WASAPI/Realtek, memoria/plazos correctos, ZIP extraído/verificado. Cierre formal pendiente de escucha y CI de la revisión.                              |

14.1–14.2 prepararon el documento y su reproducción en el motor. Los campos del
proyecto se integraron en JSON v3; persistencia y UI se implementaron después
del planificador, con aceptación integrada en 14.3.d.
Cada incremento debe dejar check correcto y documentación de lo realizado; no se
atribuyen mediciones de clips/escenas al nuevo modo.

[Reporte de las cuatro entregas](etapas-14-proyecto-editor-diagnosticos.md).

## Alcance musical

Primera versión: clips de un compás, colocados en compases completos en las cuatro
filas actuales. Una región repite su clip durante su longitud. No admite
solapamiento dentro de la misma fila; sí admite regiones contiguas y huecos.
El arreglo termina en el último fin exclusivo de región. Una copia resuelta
conserva contenido propio para separar edición y reproducción.

El [contrato](../docs/arrangement-contract.md) describe el modelo, motor e
integración implementados. No se agregan dependencias
ni estructuras de plugins, grabación o MIDI a esta entrega.

Después de 14 siguen piano roll y automatización, en ese orden del roadmap;
sus límites y entregas se concretarán antes de implementarlos. Seeking, bucles,
mapas de tempo y captura de performance también quedan fuera de esta primera
línea de tiempo.

## Siguientes pasos — actualización 2026-11-25

La entrega local solicitada reúne código, pruebas, bindings/ACL, documentación,
capturas y evidencia de 14.3.b–14.4. La comprobación previa al commit confirma
las 206 fuentes/configuraciones/pruebas contra sus hashes, además de logs,
capturas y ZIP. Se reutilizan los checks correctos del 18 de noviembre porque
el código no cambió; esta actualización modifica documentación. El manifiesto
mantiene su estado histórico de captura y no se reescribe para atribuirle CI.

1. **Publicación y CI de 14.4.** Publicar el commit cuando se solicite y verificar
   los jobs Linux/Windows de ese SHA exacto. Registrar resultados y fallos; los
   checks locales y la CI antigua del launcher no sustituyen esa ejecución.
2. **Escucha y cierre formal.** Registrar la observación explícita del arreglo
   y la pendiente del launcher por separado. Si hace falta otra audición,
   ejecutarla en el dispositivo elegido y asociar la respuesta a ese ensayo.
   No se repite la matriz de rendimiento salvo cambios o fallos que lo justifiquen.
   Cerrar 14 cuando sus criterios estén completos; «Perfecto» no confirma escucha.
3. **Piano roll: concretar el contrato de la siguiente etapa de producto.**
   El roadmap fija el orden, pero todavía no fija su implementación. El desglose
   siguiente fue la propuesta inicial; su avance actual está en el reporte de 15.

| Entrega propuesta           | Trabajo                                                                                                                                                                                                               | Criterio de aceptación                                                                                                                        |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| 15.1 — Contrato             | Definir resolución temporal, límites de notas/duración/tono/velocidad, solapamientos, transporte y relación con clips/arreglo. Resolver cómo el instrumento reproduce tono y duración: el sampler actual es one-shot. | Reglas y límites explícitos, incluyendo note-off/retrigger y compatibilidad con proyectos existentes; sin introducir MIDI externo ni plugins. |
| 15.2 — Dominio              | Modelo acotado de notas con identidad estable; crear, editar y eliminar con validación atómica.                                                                                                                       | Pruebas de límites, referencias, solapamientos según el contrato y snapshots independientes.                                                  |
| 15.3 — Motor                | Programar las notas dentro del bloque y conectar el instrumento definido en 15.1.                                                                                                                                     | Referencias independientes PCM/eventos, distintos bloques/tempos, pausa/Stop/final y cero asignaciones/liberaciones en procesamiento.         |
| 15.4 — Integración y editor | Sesiones/aplicación, esquema versionado y migraciones, exportación, IPC/ACL y piano roll visual con posición observada.                                                                                               | Guardar/trasladar/reabrir sin pérdida; reproducción y WAV consistentes; edición y observación separadas.                                      |
| 15.5 — Aceptación y entrega | Contratos integrados, frontend, flujo desktop real, diagnósticos y medición del nuevo camino.                                                                                                                         | Check/build correctos, evidencia propia, escucha y CI del SHA entregado registradas por separado.                                             |

Después del piano roll sigue **automatización**: contrato de parámetros y curvas,
evaluación determinista en el motor, persistencia/editor y verificación integrada.
Seeking, bucles, MIDI externo, grabación y plugins no quedan incorporados por
este desglose. No se implementan las etapas 15/16 en la tarea de commit.
