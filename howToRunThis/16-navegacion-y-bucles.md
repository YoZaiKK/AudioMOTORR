# Mover la posición y ensayar un rango

Disponible en canciones de piano roll y arreglos. Los patrones y el launcher
mantienen sus transportes continuos y cuantizaciones actuales.

1. Abre una canción. Con el audio cerrado, ve a **Navegación y bucle**.
2. Escribe inicio y fin en pulsos (cuartos de nota desde cero), activa
   **Repetir rango** y pulsa **Guardar rango de bucle**. El fin queda excluido
   de la repetición y debe estar dentro de la canción al activar el bucle.
3. Inicializa el piano o el arreglo y pulsa Play. Se permite reproducir la
   entrada anterior al rango; al llegar al fin se vuelve al inicio sin acumular
   redondeos. La automatización regresa a la misma posición musical.
4. Para mover la posición, pulsa Pause o Stop y espera que el transporte se
   asiente. Escribe el destino y pulsa **Mover posición**. El movimiento no
   activa Play y descarta las voces anteriores; las notas largas que comenzaron
   antes del destino no se reconstruyen.
5. El panel distingue aceptación en cola, aplicación observada, rechazo y
   resultado no observado. Si otro control activa Play antes de procesar el
   movimiento, el motor puede rechazarlo. No se reintenta automáticamente.
6. Pause congela la posición; cambiar BPM conserva esa posición. Stop vuelve
   a cero y reinicia el contador de vueltas. Cerrar/reabrir audio empieza una
   sesión detenida, sin restaurar el cursor anterior.

Los marcadores se guardan en **JSON v6**. Los proyectos v1–v5 migran con el bucle
desactivado; abrirlos no los reescribe. Solo guardar escribe el formato nuevo.
La posición en vivo y los resultados de comandos no se guardan.

**Exportar beat** continúa exportando una pasada de la canción completa,
independiente del cursor y del bucle de ensayo. De esta forma la repetición no
crea un WAV infinito ni recorta silenciosamente el archivo al rango seleccionado.

El [contrato técnico](../docs/navigation-contract.md) describe el reloj exacto,
la política de notas, los fades y los límites. El
[reporte de implementación](../progress/etapas-17.1-17.4.md) conserva la evidencia
de esta entrega. La [verificación 17.5](../progress/etapa-17.5-navegacion.md) añade
diagnósticos físicos instrumentados, capturas actuales y paquete portable local.
Escucha explícita y CI publicada siguen pendientes.

Para reproducir las comprobaciones offline usa `navigation-bench --channels 2`
con la CLI release instrumentada. `navigation-native-check` requiere seleccionar
un dispositivo exacto y produce audio real; el
[protocolo](../docs/navigation-diagnostics.md) explica los rangos y opciones.
El paquete contiene ejemplos v4/v5/v6 y un arreglo v6 con cuatro WAV relativos
en `demo/drums`; conserva esa carpeta junto al proyecto al trasladarlo.
