# ContextCall · Resultados de los cuatro P0

La mejora principal aparece al **decidir cuándo responder**. La transcripción literal no cambió. En 24 ejemplos nuevos reservados después del ajuste, el detector acertó 18 frente a 9 inicialmente. Aún falla con peticiones indirectas sin puntuación y algunas afirmaciones.

## Qué cambió y cómo usarlo

1. **Evaluación local.** Durante la captura, Flag missed help marca el instante de una oportunidad perdida. Copy diagnostics copia eventos y tiempos locales, sin audio ni texto de la reunión. Se mantienen en memoria hasta la próxima captura o hasta desmontar el panel. Incluyen capturas de segmentos, texto final o corte, señales, inicio de análisis, primer texto recibido, descartes, silencio y errores. La marca de captura corresponde al cierre del segmento, no al fin acústico exacto. El reproductor de JSONL evalúa el detector sin enviar nada al modelo. Los registros anteriores sin el campo continues se interpretan como fragmentos cerrados.
2. **Preguntas.** El detector reconoce signos antes del límite de palabras, acepta más peticiones indirectas y filtra aperturas declarativas. Si el detector de voz corta por duración, el texto sigue visible y la respuesta espera la continuación. Una espera de respaldo de 3,8 s cubre finales descartados. Hablar, preguntar manualmente o cerrar la sesión cancela la espera pendiente. Un modelo lento aún puede entregar la siguiente parte después de ese límite.
3. **Idiomas.** Settings → Projects → Copilot profile guarda la escucha y la respuesta por proyecto. Listen y Reply cambian solo la reunión siguiente. Por ejemplo, escuchar en inglés y responder en español. Auto Detect adapta la respuesta al hablante. El modelo de voz sigue siendo el elegido en Engines. Se sugiere probar Ultra en español sin forzar descargas. En FluidAudio, la variante regional se reduce a una pista de idioma.
4. **Consultoría.** Un cierre de turno despierta el análisis tras 650 ms para agrupar fragmentos cercanos. El intervalo configurado sigue como respaldo. Los temas se distinguen por clave, estado y texto normalizado, con hasta 12 avisos activos. Cambiar de estado reemplaza la tarjeta y resolver un tema la retira. El modelo debe devolver claves coherentes para que funcione la deduplicación semántica. Se acepta texto plano por compatibilidad, con deduplicación textual. Live Ideas conserva su cadencia. El cambio puede aumentar el número de solicitudes y el coste del proveedor en Consultoría.

## Comparación del detector

Cada caso puntúa solo si coincide la secuencia completa de disparos prevista, incluido el silencio. Una respuesta prematura seguida de otra correcta cuenta como fallo. Se probó la señal previa a la generación. No se evaluó la calidad de las respuestas de un modelo remoto.

| Conjunto | ES antes → después | EN antes → después | Interpretación |
|---|---:|---:|---|
| [54 escenarios](casos.tsv) | 8/24 → 24/24 | 15/30 → 30/30 | Regresión, incluye los 30 originales. El separador entre fragmentos remotos representa un corte forzado. |
| [20 adicionales](adicionales.tsv) | 3/10 → 7/10 → 10/10 | 2/10 → 7/10 → 10/10 | Segunda columna intermedia antes de ajustar las reglas con estos ejemplos. |
| [24 reservados](reserva.tsv) | 4/12 → 9/12 | 5/12 → 9/12 | Sin ajuste posterior. Muestra pequeña y sintética. |
| [Voz → detector](cadena-despues.csv) | 32/48 → 45/48 | 32/48 → 48/48 | 24 clips por idioma procesados por cada uno de dos motores. Las 48 filas por idioma no son independientes. |

En la reserva faltaron peticiones como «Nos serviría entender qué pasa cuando falla el pago» y «We'd love to hear about your past experience». Persisten activaciones ante «Como comentaba antes seguimos esperando» y «When our team started it took three weeks». Los tres errores de voz en español fueron «¿Por qué?» reconocido como «Porque». Hacer que cualquier «porque» dispare una respuesta introduciría falsos positivos.

[Regresión antes](turnos-antes.csv) · [después](turnos-despues.csv) · [adicionales antes](extra-antes.csv) · [primera pasada](extra-primera-pasada.csv) · [ajuste final](extra-despues.csv) · [reserva antes](reserva-antes.csv) · [después](reserva-despues.csv) · [voz a detector antes](cadena-antes.csv) · [después](cadena-despues.csv)

## Voz y rendimiento

Se usó el auxiliar FluidAudio instalado en este Mac con cuatro voces del sistema, Paulina, Mónica, Samantha y Daniel. Doce frases por idioma y dos voces por idioma. En cada pasada se realizaron 192 inferencias, combinando v3 y Ultra con pistas es y en. Se detallan las condiciones con pista coincidente. WER cuenta errores de palabras respecto a la referencia, preservando tildes y diferencias de formato numérico. Los tiempos son medianas de 24 solicitudes con el motor precalentado.

| Idioma y motor | WER antes → después | Mediana antes → después | Aciertos de decisión antes → después |
|---|---:|---:|---:|
| ES v3 | 6,8 % → 6,8 % | 55,1 → 42,0 ms | 16 → 23 de 24 |
| ES Ultra | 6,8 % → 6,8 % | 58,6 → 52,7 ms | 16 → 22 de 24 |
| EN v3 | 4,1 % → 4,1 % | 44,0 → 41,8 ms | 16 → 24 de 24 |
| EN Ultra | 5,5 % → 5,5 % | 41,3 → 41,6 ms | 16 → 24 de 24 |

La misma instalación procesó los clips antes y después. El cambio está en Rust y en la interfaz. Hubo compilaciones concurrentes y una sola pasada por condición. Estas diferencias de tiempo no demuestran una aceleración. Los clips son frases aisladas, sin ruido ni solapes.

[ES antes](voz-es-antes.csv) · [ES después](voz-es-despues.csv) · [EN antes](voz-en-antes.csv) · [EN después](voz-en-despues.csv)

**Prueba adicional de streaming.** Ejecuté el código Rust modificado con audio sintético a velocidad real, VAD, FluidAudio v3, unión de texto y detector. En ambos idiomas, el primer corte de la pregunta no disparó respuesta, su cierre disparó una y la repregunta breve otra. La afirmación final no disparó. [Salida por segmento](stream.txt). Este ejercicio no incluye videoconferencia, micrófono físico, respuesta generada ni medición de diarización en conversación real.

**Consultoría e idioma.** Las pruebas de Rust simularon la salida del modelo en ambos idiomas. Pasaron dos asuntos consecutivos sin espera global, supresión de una paráfrasis con la misma clave y estado, retiro del primer asunto sin perder el segundo, error, reintento y silencio deliberado. Se probaron las instrucciones de idioma para las dos modalidades y las dos profundidades, la persistencia por proyecto y el retorno al perfil. La referencia anterior de 90 s se verificó en el código inicial. No se midió latencia de un proveedor real.

## Reproducción

Desde la raíz del repositorio. El detector de referencia de ba6e345 reprodujo los 54 resultados capturados antes de editar el árbol local. Los escenarios adicionales y reservados utilizan esa misma referencia. Añadir --before a probar-turnos.py selecciona la referencia. Los ensayos de voz requieren macOS con el auxiliar y las voces disponibles.

```sh
cargo test --offline --workspace
npm run build
npm run lint
python3 docs/evaluacion/probar-turnos.py
python3 docs/evaluacion/probar-turnos.py --extra
python3 docs/evaluacion/probar-turnos.py --holdout
python3 docs/evaluacion/probar-turnos.py --voice
python3 docs/evaluacion/probar-voz.py > /tmp/voz-es.csv
python3 docs/evaluacion/probar-voz.py --english > /tmp/voz-en.csv
python3 docs/evaluacion/probar-stream.py
cargo run --offline -p contextcall-core --example replay_meeting < docs/evaluacion/reunion-sintetica.jsonl
```

Los CSV de la cadena se calculan con los resultados archivados de voz, no con los nuevos archivos temporales. Los diagnósticos de la sesión no contienen frases. El reproductor necesita el JSONL de transcripción local, que sí contiene texto. Para comparar con material real se necesita una muestra autorizada con conversación bilingüe, peticiones indirectas y dos personas hablando a la vez.

## Revisión independiente de interfaz

El subagente revisó el código y probó el bundle de escritorio en Chromium sin red con Tauri simulado. Después de las correcciones repitió las comprobaciones. La [captura final](ui-sintetica.png) usa un proyecto ficticio y una sesión simulada.

| Problema encontrado | Cambio y evidencia |
|---|---|
| Insights interceptaba el centro de Stop | El panel se limita al área de trabajo. A 880 × 720 el centro de Stop alcanza el botón con Insights abierto. |
| Posible doble inicio y cambios durante la espera | Botón y atajo simultáneos con demora simulada de 400 ms produjeron una sola solicitud. Se deshabilitan los dos selectores temporalmente. Se comprobó el envío de en-US para escucha y es-MX para respuesta. |
| Faltaba el proyecto y la pantalla prometía automatización en modo manual | Proyecto, rol e idiomas visibles. El estado vacío distingue IDLE de LIVE y el perfil manual indica ayuda bajo demanda. |
| Answer vacío y borrado de un borrador nuevo | Answer se deshabilita sin intervención remota. El nuevo borrador sobrevivió a la respuesta de la acción anterior. |
| La fila de pregunta excedía en 79 px el espacio a 480 px | Sin desbordamiento de esa fila a 480, 600 y 880 px. El panel cerrado sigue fuera de pantalla por su animación, dentro del contenedor recortado. |
| Foco oculto, diagnósticos sin datos y primera configuración | Se desactiva la interacción detrás del panel con inert. Diagnósticos se ofrece desde la primera captura. El selector inicial filtra FluidAudio según plataforma y muestra el error de enumeración de micrófonos. El primer inicio no se probó en otro sistema operativo. |

Validación de compilación y pruebas. Antes pasaban 280 pruebas Rust. Después pasaron 286, con seis excluidas de la ejecución estándar. Dos de las seis se ejecutaron aparte con FluidAudio, incluyendo la reproducción bilingüe. Las cuatro restantes requieren Claude en vivo. Pasaron las siete pruebas Python de workers, el build de interfaz y ESLint. Vite advierte sobre un paquete superior a 500 kB. No se sustituyó la aplicación instalada ni se probaron la WebView nativa, una reunión real, los modelos remotos o la accesibilidad completa por teclado.
