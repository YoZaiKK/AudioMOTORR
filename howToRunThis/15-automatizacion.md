# Automatizar volumen y panorama

Puedes abrir el [ejemplo v5](../docs/examples/automation-piano.json): siete notas
y siete puntos de volumen/panorama en dos canales, sin WAVs externos. Escribe su
ruta completa en Archivo de proyecto y pulsa Abrir proyecto.

1. Cierra el audio. Abre tu proyecto o crea notas, clips o regiones.
2. En **Automatización**, elige **Canal** y **Parámetro**. Hay 32 puntos por curva.
3. Elige una identidad libre con **Nuevo punto**, una posición en pulsos desde
   cero y un valor. Un pulso es una negra; 0.25 equivale a una semicorchea.
4. El **volumen relativo** va de 0 a 1 y multiplica el volumen manual: 0 silencia,
   0.5 reduce a la mitad y 1 conserva el nivel. Mute sigue funcionando.
5. El **panorama** va de -1 (izquierda) a 1 (derecha), con 0 al centro. Mientras
   esa curva esté activa reemplaza el panorama manual de ese canal.
6. Elige **Lineal** para una transición progresiva hasta el siguiente punto o
   **Escalonada** para mantener el valor hasta llegar al siguiente. Pulsa
   **Guardar punto**. No se permiten dos puntos en el mismo instante de una curva.
7. Selecciona un punto en el gráfico o por identidad para moverlo/cambiarlo;
   **Eliminar punto** conserva los demás. Sin puntos se usa el ajuste manual.
   Antes del primero y después del último se mantiene su valor.
8. Marca **Activar automatización** e inicializa el proyecto. No comienza hasta
   Play. Pause congela las curvas y Stop asentado las reinicia. El gráfico y los
   valores observados vienen del motor. Cierra audio para volver a editar.
9. Guarda: JSON v5 conserva todas las curvas. V1–v4 se abren con automatización
   vacía y desactivada; no se reescriben al abrir. Guarda con otra ruta para
   conservar también el archivo antiguo.
10. Exporta WAV como siempre: las mismas curvas se aplican en el motor offline.
    En arreglo/piano se mantienen los valores del final durante las colas.

Las curvas tienen una línea de tiempo absoluta: no vuelven a cero con cada
repetición de patrón o lanzamiento de clip. Su horizonte es de 4096 compases;
arreglo/piano y exportaciones finitas terminan antes cuando corresponda.
No se graban movimientos de controles ni se automatizan parámetros de plugins.

Diagnósticos del piano roll, independientes de la automatización:

```powershell
cargo run -p daw-cli --release --features offline-diagnostics --locked -- piano-bench --channels 2
cargo run -p daw-cli --release --features rt-diagnostics --locked -- piano-native-check --device "ID anunciado" --pattern beat --bpm 127.25
```

El segundo comando reproduce sonido real y requiere un dispositivo explícito.
Consulta [contrato](../docs/automation-contract.md),
[diagnósticos](../docs/piano-diagnostics.md) y
[reporte de avance](../progress/etapas-15.5-16.3.md).

## Diagnósticos y entrega 16.4

La verificación propia de curvas activas está en el [protocolo](../docs/automation-diagnostics.md)
y el [reporte de medición/paquete](../progress/etapa-16.4-automatizacion.md).
`automation-bench` no abre audio; `automation-native-check` requiere release
con `rt-diagnostics` y el ID exacto de una salida inventariada. Escucha y CI
remota se registran por separado.
