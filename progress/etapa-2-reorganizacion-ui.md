# Etapa 2 del plan de interfaz — Espacio de trabajo de escritorio

La barra superior muestra el proyecto, su estado de guardado, el modo, el
transporte, el BPM y el estado de audio informado por el motor. El contenido
se desplaza debajo de la barra. Abrir y Guardar llevan al formulario de Archivos
y colocan el foco en el campo correspondiente. La apertura sigue usando la
confirmación de la etapa 1 cuando hay ediciones pendientes.

Editor muestra Patrón, Clips y escenas, Arreglo o Piano roll según el modo
del proyecto. Arreglo conserva acceso a los clips de origen. Arreglo y Piano
roll incluyen posición y bucle en la misma vista. El intercambio MIDI está en
el editor del piano y la exportación WAV en Archivos. Sampler, Mezclador,
Entradas y Diagnóstico tienen pestañas propias. Las pestañas admiten flechas
izquierda/derecha, Inicio y Fin. Cambiar de pestaña conserva los formularios,
selecciones y tomas. Cambiar el modo usa el selector del proyecto.

## Evidencia en Windows

Se ejecutó `npm run check` sobre la revisión local basada en `71aad86`. Pasaron
132 pruebas frontend y nueve escenarios CLI, además del workspace Rust. Pasó
`npm run desktop:build -- --debug --no-bundle`.

WebView2 abrió un proyecto v6 sintético de cada modo con el audio cerrado.
En 1000 × 700 quedaron visibles el transporte y el comienzo de cada rejilla.
En 360 × 400 se vieron el transporte y el encabezado del editor. Para llegar
a la rejilla se desplaza la vista debajo de la barra. Las rejillas que exceden
el ancho tienen desplazamiento horizontal propio. No hubo desbordamiento
horizontal en la ventana en las ocho combinaciones.

| Modo            | Rejilla a 1000 × 700, px desde el borde superior | Encabezado a 360 × 400, px desde el borde superior | Capturas                                                                                                                            |
| --------------- | -----------------------------------------------: | -------------------------------------------------: | ----------------------------------------------------------------------------------------------------------------------------------- |
| Patrón          |                                              441 |                                                323 | [1000](../docs/screenshots/workspace-stage2/pattern-1000.png) · [360](../docs/screenshots/workspace-stage2/pattern-360.png)         |
| Clips y escenas |                                              480 |                                                315 | [1000](../docs/screenshots/workspace-stage2/launcher-1000.png) · [360](../docs/screenshots/workspace-stage2/launcher-360.png)       |
| Arreglo         |                                              407 |                                                336 | [1000](../docs/screenshots/workspace-stage2/arrangement-1000.png) · [360](../docs/screenshots/workspace-stage2/arrangement-360.png) |
| Piano roll      |                                              602 |                                                336 | [1000](../docs/screenshots/workspace-stage2/pianoRoll-1000.png) · [360](../docs/screenshots/workspace-stage2/pianoRoll-360.png)     |

Las pruebas de teclado comprobaron el foco al abrir un proyecto y al cambiar
de vista, así como la conservación de borradores y del modo. Escape conservó
los 121 BPM y devolvió el foco a Abrir proyecto. Descartar restauró 120 BPM.
Guardar y abrir escribió en el archivo de origen y abrió el otro proyecto.
Un guardado fallido sobre un destino existente conservó el borrador y dejó
intacto su contenido. Durante esta verificación el motor siguió cerrado.

También pasó el recorrido de exportación y reimportación MIDI en WebView2 con
salida cerrada. Se comprobó la revisión del tempo, la protección de archivos
existentes, el regreso al editor al abrir y la igualdad del WAV renderizado
por CLI antes y después de la reimportación.

Los resultados detallados y logs están en `target/workspace-stage2`.
La siguiente entrega es [definir e implementar regiones de audio](prompt-etapa-3-regiones-audio.md).
