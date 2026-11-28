# Exportar el piano a MIDI

El panel **Exportar piano a MIDI** guarda las notas y el tempo para abrirlos en
otro editor. Selecciona el modo **Piano roll** y conserva el proyecto JSON si
también necesitas sus sonidos, mezcla, automatización y bucles.

1. Indica un archivo nuevo en **Archivo MIDI de salida**. La carpeta debe existir.
2. Pulsa **Revisar exportación MIDI** y comprueba notas, compases y tempo.
3. Si aparece, acepta el redondeo del tempo a microsegundos enteros.
4. Pulsa **Guardar MIDI del piano** y comprueba la ruta en el resultado.

Se exporta toda la canción, incluido su silencio final, aunque estés escuchando
un bucle o tengas pistas silenciadas. Puedes hacerlo con audio activo. Exportar
conserva el proyecto y la reproducción. Cambiar el documento exige revisar de
nuevo. Un destino existente produce un error; usa un nombre nuevo.

No se admiten notas del mismo tono que se solapen dentro de una misma pista.
Acorta o mueve esas notas; las consecutivas y los acordes sí se admiten.
El MIDI tiene un track de tempo y cuatro tracks de piano, canales 1–4, a 96
ticks por negra y compás 4/4. No contiene audio ni reproduce automáticamente
el instrumento de senoide en otros programas.

Para comprobar el recorrido, abre [el ejemplo](../docs/examples/midi-export.json),
expórtalo y analiza el `.mid` en **Importar MIDI al piano**. Elige sus cuatro
partes en orden, incluida **Piano 2**, que está vacía. Con audio cerrado, aplica
la selección: se conservan las cinco notas, ocho compases y posición de pistas;
el tempo será el representado en el MIDI. La importación reinicia bucles y
automatización según su contrato y reasigna los slots de edición de las notas.

Desde PowerShell, sin abrir dispositivos:

```powershell
cargo run -p daw-cli --locked -- midi-export-preview --project docs/examples/midi-export.json
cargo run -p daw-cli --locked -- export-midi --project docs/examples/midi-export.json --output target/piano.mid --allow-tempo-rounding
cargo run -p daw-cli --locked -- midi-preview --input target/piano.mid
cargo run -p daw-cli --locked -- import-midi --input target/piano.mid --output target/piano-reimportado.json --parts 0,1,2,3
```

Sin redondeo, por ejemplo a 120 BPM, omite `--allow-tempo-rounding`.
Los archivos de destino de los ejemplos deben ser nuevos. Consulta el
[contrato](../docs/midi-export-contract.md) y el
[reporte de entrega](../progress/exportacion-midi.md) para límites y evidencia.
