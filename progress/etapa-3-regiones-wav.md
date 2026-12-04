# Etapa 3 — Regiones WAV en el arreglo

El editor permite importar un WAV, colocarlo por compás, moverlo y recortar
sus frames. Los WAV y los clips se ven en carriles separados y comparten
el mezclador. El formato v7 guarda las regiones y sus referencias portables.
El [contrato](../docs/wav-regions.md) describe la ventana por compases, el
recorte, las frecuencias admitidas y el comportamiento al cambiar el BPM.

## Verificación local

- `npm run check` pasó con 133 pruebas frontend, nueve escenarios CLI y los
  contratos Rust, bindings y comprobaciones de estilo del repositorio.
- El contrato `wav_region_contract` comprobó la mezcla de un clip y un WAV al
  mismo compás, la colocación a tempo fraccionario y el mismo PCM con bloques 1,
  127 y 4096. También comprobó la preparación y reproducción con motor manual,
  los recortes inválidos, la capacidad, la frecuencia y los assets ausentes.
- `npm run desktop:build -- --debug --no-bundle` compiló la ventana de Windows.
  En WebView2 se importó un WAV a 8 kHz, se movió al compás 2 y se recortó a tres
  frames desde el frame 1. El JSON y los assets se movieron a otro directorio.
  Cancelar en el diálogo de apertura conservó un cambio de BPM. Tras descartarlo,
  se abrió el proyecto reubicado y se exportó el mismo WAV byte por byte.

El ejemplo usa **95.5 BPM**. El clip y el WAV empiezan en el frame **20,105**.
La exportación mono a 8 kHz contiene **40,210 frames**. Los tres primeros
frames mezclados son `0.025`, `-0.0125` y `0.0375`. También se comprobó el
rechazo de un proyecto con el WAV ausente. La prueba en WebView2 mantuvo
cerrado el audio y usó archivos sintéticos.

![Clip y WAV colocados en el mismo compás](../docs/screenshots/wav-regions-stage3/arreglo-wav-1000.png)

[Controles de posición y recorte](../docs/screenshots/wav-regions-stage3/recorte-wav-1000.png)

Quedan para otros incrementos los efectos, mapas de tempo, fundidos por
región y edición avanzada. El proceso de recorte usa frames enteros y
conserva la frecuencia del WAV.
