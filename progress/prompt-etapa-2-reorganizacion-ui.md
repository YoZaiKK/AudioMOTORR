# Prompt para la etapa 2 del plan de interfaz

Ejecuta el siguiente encargo desde la raíz de AudioMOTORR.

```text
Implementa la segunda etapa del plan de interfaz de AudioMOTORR. Reorganiza la ventana de escritorio para que el proyecto, el transporte y el editor del modo activo sean accesibles al abrir un proyecto. Parte del HEAD real y lee `progress/plan-siguientes-pasos.md` antes de editar.

Contexto
`src/app/App.tsx` monta los paneles en una columna única. La auditoría del commit `71aad86` encontró el transporte a 9,943 px del inicio con una ventana de 1000 × 700 y a 14,871 px con 360 px de ancho. La primera etapa añade una confirmación accesible con Guardar y abrir, Descartar y abrir y Cancelar desde `src/features/project/ProjectPanel.tsx`. `useDawSession` consulta el documento actual antes de abrir y espera el guardado cuando el usuario lo elige.

Implementación
- Crea una barra persistente con nombre del proyecto, estado de guardado, modo activo, Play/Pause/Stop, BPM y estado observado del audio. Haz que abrir y guardar estén accesibles desde esa barra. Reutiliza los comandos y la confirmación de la etapa anterior.
- Presenta como editor principal el que corresponde al modo activo: Patrón, Clips y escenas, Arreglo o Piano roll. Sitúa posición y bucle junto a Arreglo y Piano roll. Mantén accesibles Automatización, Sampler y las acciones de importación y exportación en su contexto.
- Da acceso por teclado a Mezclador, Entradas y Diagnóstico desde vistas secundarias identificadas. Conserva los borradores, las selecciones y el estado de grabación cuando se cambia de vista. Distingue navegación entre vistas de cambios explícitos en el modo del proyecto.
- Conserva la apertura explícita del audio, las restricciones de edición y cambio de modo y la distinción entre comandos pendientes y estado confirmado por el motor. Mantén la compatibilidad con archivos v6 y las migraciones existentes.

Criterios y verificación
- En WebView2 a 1000 × 700, al abrir un proyecto de cada modo, el transporte y el área inicial de su editor aparecen en la primera pantalla.
- A 360 × 400, el transporte y el acceso al editor están a la vista. El desplazamiento horizontal de rejillas amplias queda dentro de cada rejilla.
- Verifica con teclado el acceso a las vistas, el foco al cambiar de vista y el diálogo de cambios sin guardar. Repite Cancelar, Descartar y Guardar y abrir con un proyecto de ejemplo temporal. Confirma que un fallo de guardado impide abrir otro archivo.
- Comprueba que abrir y cambiar de vista mantienen el audio cerrado hasta una acción explícita. Verifica en pruebas que los estados de transporte proceden de snapshots, incluido un comando pendiente. En el navegador, conserva el aviso y los bloqueos de operaciones nativas.
- Ejecuta `npm run check` y `npm run desktop:build -- --debug --no-bundle`. Prueba la ventana real con archivos de ejemplo y registra capturas y resultados para los tamaños acordados. Usa fixtures sintéticos para cualquier flujo de entrada.

Entrega
Actualiza el plan y el estado en `progress` con los resultados. Deja listo y enlazado un prompt de etapa 3 para acordar el contrato de regiones de audio y entregar el flujo importar WAV, colocar, mover o recortar, guardar, reabrir y exportar. Cierra esta tarea con la etapa 2 verificada y el prompt de etapa 3 preparado.
```
