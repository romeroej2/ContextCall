# Cómo se midió la transcripción en el Mac M4

Ejecución local del 29 de diciembre de 2026 en Apple M4 con 24 GB y macOS 27.2.1. No se usaron reuniones privadas. No se modificó la configuración de ContextCall.

## Muestra y reproducción

- Fuente pública [FluidInference/FLEURS](https://huggingface.co/datasets/FluidInference/fleurs). Primeras 41 frases por idioma de hasta 14 segundos en el orden del archivo JSON. Se reservó la primera de cada idioma para calentar el modelo con tres segundos y luego con la frase completa. Quedaron 40 frases de inglés estadounidense (352,60 s, 845 palabras) y 40 de español latinoamericano (417,66 s, 890 palabras). Audio mono a 16 kHz. El manifiesto permite comprobar la identidad de los archivos.
- Se envía el audio acumulado desde el inicio de la frase cada 3 segundos y al final, sin acceso a audio futuro. El límite de 14 segundos aproxima la ventana de ContextCall. Cada actualización reemplaza la hipótesis anterior. Por ejemplo, una frase de 8,76 segundos genera tres inferencias, con 3, 6 y 8,76 segundos disponibles.
- Por modelo se midieron 133 actualizaciones en inglés y 159 en español. Las primeras seis frases de cada idioma se reprodujeron al ritmo real (19 y 21 actualizaciones). Para las otras 34 se reprodujeron las mismas ventanas sin pausas, y se calculó la espera que se acumularía si una petición anterior estuviera pendiente. Los tiempos de inferencia se midieron en todas las llamadas. No se simularon resultados de modelos.
- Se probaron los motores por separado, en orden v3, Ultra, Nano y 2.0, con idioma explícito. Los Parakeet usan el ejecutable instalado de ContextCall con FluidAudio/Core ML y su comunicación JSON/base64. Cohere usa los pesos oficiales sin cuantización adicional con MLX Audio 0.6.13 y MLX 0.33.0, en el proceso Python, en modo literal, sin tiempos de palabra opcionales y con un máximo de 192 tokens. La implementación de Parakeet también calcula información temporal. Se compara el coste de estas rutas de ejecución, no únicamente las arquitecturas. Las descargas de pesos restantes continuaron en segundo plano.
- Se excluyen carga y calentamiento, lectura WAV, detección de silencios, unión de palabras ya publicadas, doble canal, diarización, red de inferencia, interfaz y generación de respuestas. No es una llamada en vivo ni una prueba de la app completa. Leer frases cortas con el idioma indicado no representa interrupciones, ruido, voces simultáneas ni alternancia de idiomas.

## Interpretación de los CSV

- **WER** mide sustituciones, inserciones y omisiones sobre el total de palabras de referencia, con la última hipótesis por frase. Se aplica Unicode NFC, minúsculas y separación por secuencias de caracteres de palabra. Se conservan tildes y números. El indicador sin cifras excluye las referencias con dígitos y no convierte números a palabras.
- **Mediana y p95** miden los milisegundos transcurridos desde que está disponible cada ventana hasta recibir texto. El percentil usa el rango entero superior. La primera actualización espera además tres segundos de audio. La columna p95_1x_ms incluye la espera de cola y del reloj solo en el subconjunto a velocidad natural. Con tan pocas observaciones es sensible a valores extremos. p95_fin_con_cola_ms mide el retraso al cerrar cada frase, incluida la cola calculada en las reproducciones aceleradas.
- **RTF** divide todo el tiempo de inferencia, incluidas las repeticiones de prefijos, entre la duración original del audio. Un valor de 0,1 indica 100 ms de trabajo por segundo de audio. No equivale a uso de CPU. supera_3s cuenta inferencias mayores que el intervalo habitual de actualización.
- **Revisiones** suma la distancia mínima en palabras entre cada hipótesis provisional y cualquier prefijo del resultado final del mismo modelo. Se divide entre las palabras provisionales emitidas. Estima cuánto cambia lo mostrado, sin penalizar añadir texto al final. No mide exactitud y puede favorecer hipótesis breves.
- **Intervalos** expresa WER del modelo menos WER de la referencia en puntos porcentuales. Se remuestrean las 40 frases emparejadas 5.000 veces con reemplazo y semilla 23. Los percentiles 2,5 y 97,5 son exploratorios y no corrigen comparaciones múltiples. Si abarcan cero, no se distingue con claridad al ganador. El muestreo no comprueba independencia de hablantes.
- En los datos por modelo, paced indica reproducción 1× y final identifica el cierre de frase. Las referencias y los errores se incluyen solo al cierre. El tiempo lag_ms incluye cola y compute_ms incluye únicamente la llamada al motor.

## Repetición

En una carpeta aparte con los scripts, requirements.txt y audio.sha256, usar el helper instalado en /Applications/ContextCall.app/Contents/MacOS/contextcall-fluidaudio con ambos Parakeet disponibles. SHA-256 del helper probado `efa650dd4abbcab43be9aa2135400bfbc245a13001d1727930ff44a4a171068f`. El script prepare.py descarga el audio, los metadatos y unos 5,2 GB de pesos. Las versiones y huellas de los dos modelos están en ese script.

```sh
uv venv --python 3.12
uv pip install -r requirements.txt
.venv/bin/python prepare.py
for model in v3 ultra cohere-transcribe-2.0-nano cohere-transcribe-2.0
do
  HF_HUB_OFFLINE=1 .venv/bin/python benchmark.py "$model" || exit 1
done
.venv/bin/python metrics.py
```
