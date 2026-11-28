# Importar un archivo MIDI

1. Abre la aplicación de escritorio y ve a **Importar MIDI al piano**.
2. Introduce la ruta de un archivo `.mid` y pulsa **Analizar MIDI**. Analizar no
   cambia tu canción ni inicia audio.
3. Selecciona hasta cuatro partes de pista/canal. El orden de selección determina
   las pistas del piano. Revisa las notas dibujadas y los avisos de capacidad.
4. Si hay controles/instrumentos MIDI descartados o ajustes de tiempo, acepta el
   aviso solo si quieres importar las notas con esas diferencias. Los cambios de
   tempo/compás y las partes incompatibles impiden aplicar.
5. Cierra audio y libera cualquier preparación de samples. Pulsa
   **Reemplazar piano con selección MIDI**. Se reemplazan todas las notas del
   piano y el tempo, se reinician bucles y automatización y se activa Piano roll.
   Se conserva el mezclador actual, incluidos sus mutes.
6. Edita las notas si lo necesitas. Guarda el proyecto JSON v6 y después inicializa
   el instrumento de piano para reproducirlo. Exportar WAV recorre la canción completa.

La importación admite archivos MIDI 0/1, tempo fijo entre 20 y 300 BPM y compás
4/4. Cada parte seleccionada debe caber en 64 notas, tonos MIDI 24–84 y 64 compases.
El piano usa senoides; los programas/instrumentos del MIDI no cambian su sonido.
La vista previa conserva el contenido analizado aunque después cambie el archivo.
Vuelve a analizar para incorporar cambios del archivo.

Para probar sin música externa genera ejemplos originales:

```powershell
node scripts/midi-fixtures.mjs target/midi-assets
cargo run -p daw-cli -- midi-preview --input target/midi-assets/four-parts.mid
cargo run -p daw-cli -- import-midi --input target/midi-assets/four-parts.mid --output target/imported.json --parts 0,1,2,3
```

`running-rounded.mid` requiere `--allow-lossy`; `variable-tempo.mid` y
`truncated.mid` permiten comprobar rechazos. La salida JSON debe ser un archivo
nuevo. El proyecto guardado contiene las notas y no necesita el MIDI original.
El [contrato](../docs/midi-import-contract.md) detalla el alcance y las conversiones.
