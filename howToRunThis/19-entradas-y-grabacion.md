# Entradas MIDI, tomas del piano y captura WAV

El panel **Entradas y grabación** reúne tres flujos. Pulsa **Actualizar entradas
MIDI y audio** para enumerar hardware; esta consulta no graba ni reproduce nada.
La app requiere Windows/WebView2 para la entrega desktop probada.

## Tocar desde MIDI

1. Selecciona **Piano roll** en el modo del proyecto y cierra audio/preparaciones.
2. Elige puerto MIDI, pista de destino, canal o Todos y salida de audio.
3. Pulsa **Abrir MIDI y monitorizar**: abre la salida e inicia el instrumento vacío
   y su transporte. Toca notas MIDI 24–84 con el teclado/controlador.
4. Revisa contadores de recepción, ignorados, errores, eventos tardíos y voces.
5. Pulsa **Cerrar monitor MIDI y audio** para liberar puerto, voces y salida.

Se usa la senoide y mezcla estática del proyecto. Las notas existentes del piano
no se reproducen en este monitor. Sustain/programas/otros controles se ignoran;
el pedal no prolonga notas. Ante desconexión o desbordamiento, cierra y abre de
nuevo; no se reenvían eventos antiguos. No hay selección automática de puerto.

## Grabar y aceptar una toma MIDI

1. Ajusta antes la duración del piano; la toma tendrá esos 1–64 compases.
2. Con el monitor abierto, elige 0–4 compases de conteo previo y pulsa
   **Grabar toma MIDI**. Reinicia el transporte; el conteo es visual, sin clic.
3. Interpreta después del conteo. **Finalizar toma MIDI** permite terminar antes;
   al llegar a la duración se cierra automáticamente. Las notas aún sostenidas
   se cierran y se cuentan. Pausa/Stop o cerrar audio durante la toma la rechazan.
4. Revisa estado y vista previa. Finaliza primero y cierra el monitor.
5. Elige cuantización explícita o Sin cuantizar y pulsa **Aceptar toma MIDI en su
   pista**. Solo reemplaza la pista de la toma; las otras notas/mezcla/curvas/bucles
   se conservan. Guarda el proyecto para conservar los cambios.

**Descartar toma MIDI** conserva el piano. No se aceptan tomas con saturación,
notas duplicadas sin release, más de 64 notas, proyecto cambiado o solapamientos
creados al cuantizar. La exportación MIDI y WAV usa el piano aceptado; la toma
transitoria no se guarda dentro del JSON hasta aceptarla.

## Grabar una entrada de audio

1. Elige una **Entrada de audio**. El panel propone rate/canales compatibles;
   el micrófono Realtek inventariado admite estéreo a 48 kHz.
2. Indica un archivo WAV nuevo y de 1 a 10 segundos. A frecuencias altas el límite
   adicional de 1048576 frames puede reducir la duración máxima.
3. **Grabar entrada a WAV** inicia la captura. No activa retorno a altavoces.
4. **Finalizar captura WAV** guarda las muestras completas recibidas hasta allí.
   **Cancelar captura y eliminar archivo nuevo** descarta una toma aún incompleta.
5. Comprueba WAV listo, frames, pico y pérdidas. Un desbordamiento/error rechaza
   la toma y elimina su archivo parcial cuando es posible.
6. Con audio cerrado, elige slot y pulsa **Preparar WAV capturado en sampler**.
   Conserva las otras referencias de samples; todos deben compartir su frecuencia.
   Revisa la preparación en el sampler y guarda el proyecto para copiar assets.

El archivo usa float32. No se mezclan dos canales a mono ni se cambia su frecuencia
automáticamente. La latencia mostrada es la diferencia de timestamps informada por
el backend; no representa compensación ni medición acústica.

## CLI

Desde la raíz; usa los IDs exactos de la enumeración y destinos nuevos:

```powershell
cargo run -p daw-cli --features native-midi --locked -- midi-inputs
cargo run -p daw-cli --features native-audio --locked -- audio-inputs
cargo run -p daw-cli --features native-midi --locked -- monitor-midi --input "MIDI_ID" --seconds 5
cargo run -p daw-cli --features native-midi --locked -- record-midi --input "MIDI_ID" --output target/toma.json --bars 4 --count-in 1 --quantize 24 --row 0
cargo run -p daw-cli --features native-audio --locked -- record-audio --input "AUDIO_ID" --output target/captura.wav --seconds 3 --sample-rate 48000 --channels 2
```

CLI usa pistas 0–3; la UI muestra Piano 1–4. `record-midi` acepta la toma correcta
y guarda un proyecto nuevo; no reemplaza uno existente. Si falla o no hay notas,
no crea proyecto. `record-audio` devuelve el WAV finalizado y sus métricas.

Para comprobar el flujo completo sin teclado ni micrófono:

```powershell
cargo run -p daw-cli --example recording_fixture --locked -- target/mi-fixture-nuevo
```

La carpeta debe ser nueva. Genera un proyecto previo, una toma de tres notas con
conteo previo, proyecto/MIDI aceptados, WAV estéreo sintético de 2048 frames,
proyecto con sample portable y `verification.json`. Es evidencia manual/sintética,
no una grabación física. Consulta el [contrato](../docs/recording-contract.md) y
el [reporte](../progress/etapas-19-21-entradas-grabacion.md) para aceptación y límites.
