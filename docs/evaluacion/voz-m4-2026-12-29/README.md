# Transcripción en tiempo real en el Mac M4

Para ContextCall mantendría Parakeet v3 en inglés y Ultra en español durante la reunión. Probaría Cohere 2.0 para refinar la transcripción en español al terminar. Nano fue más estable que ambos Parakeet en el texto provisional y empató en errores con Ultra en español, aunque tardó más en devolver texto.

| Idioma | Modelo | Errores | WER | Mediana por actualización | p95 | Palabras provisionales revisadas |
|---|---|---:|---:|---:|---:|---:|
| Inglés | v3 | 32/845 | 3,79 % | 82 ms | 170 ms | 7,57 % |
| Inglés | Ultra | 40/845 | 4,73 % | 83 ms | 168 ms | 4,42 % |
| Inglés | Nano | 38/845 | 4,50 % | 176 ms | 284 ms | 2,07 % |
| Inglés | Cohere 2.0 | 27/845 | 3,20 % | 392 ms | 612 ms | 2,13 % |
| Español | v3 | 24/890 | 2,70 % | 90 ms | 250 ms | 9,58 % |
| Español | Ultra | 15/890 | 1,69 % | 74 ms | 113 ms | 5,36 % |
| Español | Nano | 15/890 | 1,69 % | 200 ms | 306 ms | 1,45 % |
| Español | Cohere 2.0 | 8/890 | 0,90 % | 470 ms | 1.100 ms | 1,09 % |

En español Cohere 2.0 bajó la tasa de error 0,79 puntos porcentuales frente a Ultra (intervalo exploratorio del 95 % de −1,54 a −0,22). En inglés la diferencia frente a v3 fue de −0,59 puntos (−1,91 a +0,49). Sin referencias con cifras, v3 obtuvo 2,79 % en inglés y Cohere 2.0 un 2,93 %. En español la ventaja de Cohere 2.0 se mantuvo con 1,05 % frente a 1,84 % de Ultra.

Ninguna de las 1.168 inferencias superó los tres segundos. Estos tiempos se suman a la espera para recibir audio. La prueba mide una sola pista de voz leída con modelos calientes. Se reprodujeron 6 de 40 frases por idioma al ritmo real y se enviaron las demás ventanas sin pausas. La prueba no estima el tiempo de respuesta del copiloto ni el rendimiento conjunto de dos canales con diarización. Las rutas de ejecución difieren entre FluidAudio y MLX.

[Protocolo y reproducción](metodo.md) · [Resultados](resumen.csv) · [Intervalos](intervalos.csv) · [v3](v3.csv) · [Ultra](ultra.csv) · [Nano](cohere-transcribe-2.0-nano.csv) · [Cohere 2.0](cohere-transcribe-2.0.csv)
