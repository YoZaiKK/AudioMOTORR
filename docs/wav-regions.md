# Regiones WAV en el arreglo

En modo **Arreglo**, el editor muestra los clips y las regiones WAV en carriles
separados de cada pista. Elige una celda libre en **Regiones WAV**, escribe la ruta
del archivo y un compás inicial y pulsa **Importar y colocar WAV**. El editor
calcula una ventana inicial que contenga el archivo al BPM actual. Selecciona la
región en la rejilla para moverla o cambiar la ventana y el recorte. El origen y
la duración del recorte se expresan en frames del WAV. El primer frame es 0 y el
primer compás que muestra la interfaz es 1.

El proyecto admite ocho regiones WAV por pista en cuatro pistas, además de los
clips. Las ventanas WAV de una misma pista pueden tocarse en el borde. Pueden
coincidir con clips y con WAV de otras pistas. Los WAV comparten los 16 slots y
los límites del banco de muestras. Cada recurso admite hasta 1,048,576 frames
con los formatos PCM16 y float32 del lector existente. La importación comprueba
el archivo antes de añadir su referencia. Eliminar una región deja la muestra
disponible en el proyecto. Para sustituir una muestra protegida, elimina primero
las regiones que la usan.

## Reloj y mezcla

El inicio de un compás se alcanza en el primer frame en que la fase musical
llega a su borde. A tempo constante, el frame de salida de un compás con índice
`b` es `ceil(b × 240 × frecuencia / BPM)`. A partir de ese frame se lee un
frame de origen por cada frame de salida. Termina al alcanzar el último frame
del recorte o el borde exclusivo de la ventana de compases. El resto de la
ventana aporta silencio. La exportación dura hasta el final de la última ventana
de clip o WAV. La opción de cola puede extender las voces de los clips.

Los WAV mantienen su frecuencia. La preparación y la exportación requieren
la misma frecuencia y una salida compatible con sus canales. El mono se duplica
en estéreo y el estéreo conserva sus canales. Cada región se mezcla en el canal
de su pista, con ganancia, panorama, mute y automatización del mezclador. Los
clips conservan las rutas de sus slots. En un arreglo con WAV se usa margen de
mezcla para hasta 16 voces de clips y cuatro regiones WAV simultáneas.

Con audio cerrado, cambiar el BPM cambia la posición y la longitud en frames
de las ventanas de compases. El recorte del archivo conserva sus frames. Una
ventana más corta puede cortar parte del recorte. El BPM de un arreglo con WAV
se edita con el audio cerrado. Para navegación y bucles, el motor calcula el
origen de PCM a partir de la fase actual. Durante la rampa de pausa o parada,
el WAV mantiene el frame actual mientras baja la ganancia. Los bordes de un
recorte son cortes directos.

## Guardado y salida

Guardar lleva los WAV al directorio de assets del proyecto. Los documentos con
regiones WAV se guardan en v7. La sección `audio_regions` tiene cuatro filas de
ocho celdas opcionales. Cada región declara `sample_slot`, `start_bar`,
`length_bars`, `source_start`, `frame_count` y `sample_rate`. Los archivos sin
regiones WAV se siguen guardando en v6. La apertura valida las referencias, la
frecuencia y el alcance de los recortes antes de sustituir el documento. Puedes
trasladar el JSON junto con su directorio de assets.

Para exportar, abre **Archivos** y pulsa **Exportar beat**. La interfaz propone
la frecuencia de la primera región WAV. Para escuchar, usa **Preparar samples
del proyecto**, abre **Sampler**, inicializa el arreglo y pulsa **Play**. El
PCM se prepara fuera del procesamiento de audio. Efectos, mapas de tempo,
fundidos de región y _time stretching_ quedan para incrementos posteriores.
