# Cierre de las etapas 19–21 en el alcance acordado

Fecha: 2026-11-29. El usuario confirmó completar y consolidar entrada MIDI,
tomas MIDI y captura WAV, con **pruebas sintéticas y enumeración**, sin controlador
ni captura física de micrófono. Las tres rutas de software están implementadas;
las pruebas físicas no son un requisito de esta aceptación acordada.

## Entrega anterior comprobada

El commit `99c92e2b448a8dd1df987b360dad28a1405a7de1` quedó publicado en
`origin/main`. El [run 46209540935](https://github.com/YoZaiKK/AudioMOTORR/actions/runs/46209540935)
terminó correctamente tanto en `headless-linux` como en `desktop-windows` para
ese SHA exacto. La consulta se verificó a las 09:42:59 UTC del 29 de noviembre.
Este resultado corresponde a la entrega anterior; la consolidación requiere su
propia ejecución de CI después del push.

La [evidencia original](evidencia-entradas-grabacion-19-21.json), las capturas
WebView2 y el ZIP de esa entrega conservan sus hashes y resultados históricos.
No se atribuyen esas imágenes ni esos ejecutables a la revisión de consolidación.

## Los tres ajustes

1. **Entrada MIDI:** el callback utiliza rechazos de tamaño fijo cuando encuentra
   datos inválidos, una cola llena o un fallo latente. La construcción de mensajes
   `AudioError` queda en la llamada de control/manual. Una prueba instrumentada
   comprueba cero asignaciones y liberaciones también con saturación, fallo,
   SysEx ignorado y timestamps inválidos. El check local y CI Windows ejecutan
   esta prueba con `native-midi,rt-diagnostics`; no requiere puertos reales.
2. **Tomas MIDI:** mientras el ID solicitado no coincide con el observado, el
   panel muestra que espera confirmación del motor, oculta la vista previa vieja
   y bloquea descartar con MIDI abierto. Tras cerrar la entrada permite descartar
   una solicitud no observada. Las pruebas cubren ambas transiciones.
3. **Captura WAV:** cancelar una toma incompleta con limpieza correcta produce
   estado cancelado sin alerta de error. Si no se puede retirar el archivo,
   conserva el motivo y la ruta en un fallo visible. Un archivo ya completado
   permanece intacto ante una cancelación tardía. La prueba de eliminación
   denegada usa inyección de errores, sin cambiar permisos del sistema.

No cambia el esquema de proyecto v6, los bindings ni las dependencias.

## Verificación de esta consolidación

Los comandos, resultados y hashes de fuentes se registran en
[evidencia de cierre](evidencia-cierre-19-21.json). El check completo incluye
frontend, build, escenarios CLI, workspace Rust y contratos de memoria. Las
pruebas release dedicadas verifican también el callback MIDI y la limpieza WAV.
Ninguna prueba nueva abre una entrada física.

Resultado local correcto: `npm run check` completo (09:50:20–09:56:43 UTC),
**121 tests frontend**, **68 tests unitarios de audio con las tres features
nativas/diagnóstico** y **18 pruebas release dedicadas**: 10 contratos, dos de
procesamiento/memoria, cuatro de captura y dos del parser/callback MIDI.
Bindings, lockfiles y esquema v6 conservados. Los warnings ya conocidos de
ts-rs sobre atributos serde no alteran la validación estricta en runtime.

El paquete portable previo sigue siendo el artefacto de `99c92e2`; este cierre
entrega código fuente y documentación mediante commit/push. No reemplaza ese ZIP.

## Continuidad

El siguiente incremento de producto es definir el contrato de pistas de audio y
edición de regiones: referencias a assets, posición/duración, mezcla y exportación
offline antes de ampliar el editor. Efectos/ruteo, mapas de tempo, plugins y time
stretching siguen después de esa decisión. La medición con controlador y la
captura acústica podrán añadirse cuando haya hardware y autorización específicos.
