# Crear una canción con el piano roll

Puedes empezar abriendo el [ejemplo portable](../docs/examples/piano-roll.json):
siete notas en cuatro pistas, dos compases y ningún WAV necesario. Usa su ruta
completa en **Archivo de proyecto** y pulsa **Abrir proyecto**.

1. Abre la aplicación Tauri y cierra cualquier sesión de audio. Descarta un banco
   WAV preparado si está retenido: este instrumento no necesita samples.
2. En **Modo del proyecto**, selecciona **Piano roll**.
3. En el panel **Piano roll**, elige una de las cuatro pistas y una identidad
   libre (0–63). **Nueva nota** busca el primer espacio libre de esa pista.
4. Elige **Tono** y **Velocidad**, luego **Inicio en pulsos** y **Duración en
   pulsos**. Un pulso es una negra: 0.25 es una semicorchea. El tono 60 es Do4;
   69 es La4. Pulsa **Guardar nota**.
5. Selecciona una nota en la cuadrícula para cambiar tono, inicio o duración y
   guardarla de nuevo. También puedes seleccionarla con Tab y Enter/Espacio.
   **Eliminar nota** libera su identidad. Se permiten acordes y solapamientos.
6. Ajusta **Compases del piano** (1–64) y pulsa **Cambiar duración del piano**.
   No se permite acortar dejando notas fuera de la canción.
7. Elige la salida y frecuencia del piano. Pulsa **Inicializar instrumento de
   piano**; comienza detenido. Usa los controles de transporte Play/Pause/Stop.
   La mezcla de la pista 1 corresponde al canal 1, y así sucesivamente.
8. El sonido es una senoide polifónica con envolventes cortas. Hasta 16 voces
   pueden coexistir, incluidas sus colas. El panel informa si se rechazan notas
   por llegar al límite. La posición mostrada viene del motor.
9. Al terminar quedan las colas y el transporte sigue Playing. Para reiniciar,
   espera a que Stop se asiente y pulsa Play. Cierra el audio para editar.
10. Guarda desde **Proyecto y exportación**: se escribe JSON v4. Al abrir v1/v2/v3
    se conserva su contenido y se añade un piano vacío en memoria. Usa otra ruta
    si quieres conservar también el archivo antiguo al guardar.
11. Exporta la canción completa como WAV. **Completar colas** conserva el release;
    **Cortar** termina en el límite musical. El destino debe ser nuevo.

Desde CLI, sin abrir audio:

```powershell
cargo run -p daw-cli --locked -- project-check --project C:\beats\piano.json
cargo run -p daw-cli --locked -- export-beat --project C:\beats\piano.json --output C:\beats\piano.wav --tail finish --block-size 127
```

Para este modo, `--bars` debe quedar en uno; la duración viene del proyecto.
Las notas forman una canción independiente: no sustituyen ni se insertan en
clips/regiones existentes. [Contrato del instrumento y formato](../docs/piano-roll-contract.md).
