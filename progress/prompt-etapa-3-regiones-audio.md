# Prompt para la etapa 3 del plan de AudioMOTORR

Ejecuta el encargo desde la raíz del repositorio.

```text
Define e implementa el primer flujo de regiones de audio en el arreglo de AudioMOTORR. Lee el plan en progress/plan-siguientes-pasos.md, el formato de proyecto y los contratos de arreglo y render. Parte del estado real del repositorio y conserva la protección de cambios y las vistas de escritorio de las etapas 1 y 2.

Contrato
- Especifica cómo se distingue una región WAV de una región de clips. Fija los límites de pistas, regiones, tamaño y PCM preparado conforme a la arquitectura existente. Decide y documenta el origen de tiempo en el arreglo, la conversión de posición musical a frames de salida, el recorte en frames de origen, el extremo final exclusivo y la política cuando cambia el BPM.
- Define la combinación de las regiones WAV con los clips existentes, los solapamientos, las reglas de ganancia y canales, y el final del render. Para la primera entrega, trabaja a frecuencias compatibles con la preparación existente y rechaza las demás con un mensaje claro. Excluye efectos, mapas de tempo y time stretching.
- Define las referencias portables a WAV, el guardado atómico y la migración de proyectos existentes si hace falta una versión nueva. Verifica referencias inválidas, límites y archivos ausentes antes de sustituir el documento. Aplica las restricciones actuales de edición y apertura del audio.

Implementación
- Entrega un recorrido desde la vista Arreglo para importar un WAV, colocarlo, moverlo o recortarlo, guardar, reabrir y exportar. Muestra posición, duración y recorte. Mantén accesibles el transporte y las demás vistas introducidas en la etapa 2.
- Reutiliza la preparación de PCM y el render offline donde corresponda. Mantén la lectura de archivos y la preparación fuera del callback. Comparte las reglas de tiempo entre la escucha y la exportación cuando ambas utilicen el arreglo.
- Preserva los proyectos con patrones, clips y notas existentes, su modo, y el flujo de confirmación al abrir otro documento.

Verificación
- Usa un WAV sintético con marcadores conocidos. Verifica con pruebas de dominio/render los límites, posición exacta en frames, recorte, duración y consistencia entre tamaños de bloque. Incluye un arreglo con clips ya existentes y un error de asset ausente.
- Guarda un proyecto, mueve el JSON con sus assets, reabre y exporta WAV. Compara los frames y muestras esperados tras la reubicación. Repite el flujo en WebView2 con un ejemplo temporal y verifica la protección contra pérdida de cambios.
- Ejecuta npm run check y el build debug de Windows. Registra los comandos ejecutados, los resultados y las capturas del flujo de arreglo. La verificación de esta entrega puede realizarse completa con WAV sintéticos y salida de audio cerrada en WebView2.

Entrega
Actualiza el plan, checklist y estado en progress. Enlaza el contrato y la evidencia. Describe qué casos cubre el primer incremento y qué decisiones quedan para efectos, mapas de tempo y edición avanzada.
```
