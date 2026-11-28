# Plan de importación MIDI — etapas 18.1–18.4

El usuario autorizó implementar las cuatro fases propuestas de importación de
archivos MIDI, consolidarlas en un commit y hacer push. Base local `bc2fc16`.

| Fase | Alcance                                                 | Criterio de salida                                                                                              |
| ---- | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| 18.1 | Contrato, límites, modelos de vista previa y selección. | Política explícita para partes, tempo, compás, conversión de ticks y pérdidas.                                  |
| 18.2 | Lector SMF 0/1 PPQN acotado y conversión a notas.       | Fixtures originales, truncación/corrupción, running status, capacidad y resultados exactos.                     |
| 18.3 | Aplicación, CLI e IPC tipado.                           | Importación atómica y con audio cerrado; receipt vigente, v6 portable, reproducción/exportación comprobadas.    |
| 18.4 | Panel de análisis/selección/vista previa y aceptación.  | Gates UI/backend, pruebas completas/release, GUI real, capturas, paquete extraído, documentación y publicación. |

El [contrato](../docs/midi-import-contract.md) fija el subconjunto implementado.
El [reporte de entrega](etapas-18.1-18.4.md) registra resultados y estado de
publicación. Grabación, puertos MIDI, exportación SMF, mapas de tempo/compás y
plugins siguen fuera de este incremento. Los pendientes históricos de escucha
no se cierran por publicar esta revisión o aceptar el desarrollo en general.
