# Arreglo completo: editar, guardar, reproducir y exportar

1. Abre la app Tauri. Con el audio cerrado, prepara WAVs desde el sampler o abre
   un proyecto con sus samples. Deben tener la misma frecuencia que la sesión.
2. Crea o edita clips en las filas de **Clips y escenas**. Una región utiliza un
   clip de su misma fila; los números de fila/clip empiezan en cero.
3. En **Línea de tiempo**, elige fila, identidad libre, clip, compás inicial y
   longitud. Los compases de la interfaz empiezan en uno. Pulsa **Guardar región**.
4. Selecciona una región en la pista para cambiar inicio/longitud y guardarla otra
   vez. **Eliminar región** conserva el clip; **Nueva región** selecciona un hueco
   libre. Las regiones de la misma fila pueden tocarse, pero no superponerse.
5. Selecciona **Arreglo** en el modo del proyecto. Guarda: el JSON v3 conserva todas
   las regiones y copia los WAV junto al archivo. También abre archivos v1/v2,
   migrados en memoria sin reescribir el original al abrir. Guardar después escribe
   v3; elige otra ruta para conservar también el archivo anterior.
6. Prepara los samples del proyecto y pulsa **Inicializar proyecto (arreglo)**
   desde el sampler. Elige tu dispositivo explícitamente y pulsa Play. La posición,
   las regiones activas y el final vienen del motor.
7. Al terminar la canción dejan de programarse notas; los samples completan sus
   colas y el transporte continúa Playing. Para empezar de nuevo, espera a que
   Stop se asiente y pulsa Play. Pause conserva la posición.
8. Exporta desde **Proyecto y exportación**. En modo Arreglo se usa la duración
   completa del documento. **Completar colas** conserva los finales naturales;
   **Cortar** termina en el límite musical. El destino debe ser nuevo.

Para CLI:

```powershell
cargo run -p daw-cli --locked -- project-check --project C:\beats\song.json
cargo run -p daw-cli --locked -- export-beat --project C:\beats\song.json --output C:\beats\song.wav --tail finish --block-size 127
```

No uses `--bars` distinto de uno para un arreglo: su duración viene de las regiones.
La exportación de patrón y `--scene` conserva el significado de repetición.
Para editar regiones o cambiar modo, cierra el audio. No se guarda una performance
de lanzamientos ni voces/posición de reproducción dentro del archivo.

Diagnósticos explícitos del arreglo:

```powershell
cargo run -p daw-cli --release --features offline-diagnostics --locked -- arrangement-bench --channels 2
cargo run -p daw-cli --release --features rt-diagnostics --locked -- arrangement-native-check --input-dir C:\fixtures --device "ID anunciado" --pattern beat --bpm 127.25
```

El runner nativo requiere `kick.wav`, `snare.wav`, `hat.wav` y `accent.wav`, de más
de cero y hasta dos segundos, y abre audio real. `--sections 1|2` selecciona cuatro
u ocho compases. Los contadores no sustituyen una observación de escucha.
