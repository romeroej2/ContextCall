# Cómo mejorar el acompañamiento de ContextCall en reuniones

**Recomendación de producto** · Resolver primero cuándo ha terminado de hablar la otra persona, qué pidió y en qué idioma quiere recibir ayuda el usuario. En paralelo, probar Ultra como opción sugerida para español en Mac. La inversión siguiente es que Consultoría recuerde el objetivo, distinga lo resuelto de lo pendiente y muestre evidencia. Meter más modelos o más botones de entrada tiene menos valor por ahora.

La pregunta que guiaría cada prueba es **¿llegó una ayuda correcta antes de que se perdiera la oportunidad de usarla?** Una transcripción impecable puede producir cero ayuda. Un texto imperfecto puede bastar para detectar que falta un responsable.

## 1. Qué explica la diferencia entre escenarios

Revisión del árbol de trabajo sobre `ba6e345`, incluidos cambios locales sin confirmar. Las rutas de código describen ese árbol. No se comprobó que el binario instalado contenga todos esos cambios. No se leyeron conversaciones de clientes ni se alteró la configuración.

| Situación | Evidencia local | Consecuencia y decisión |
|---|---|---|
| Entrevista estructurada | Ya hay respuesta breve, profundización, CV, STAR, contexto y reglas contra inventar experiencia. [Prompts](../../crates/contextcall-core/src/intelligence/interview_engine.rs#L87) | Conservar lo que funciona. Usar estas preguntas completas como control de regresión. |
| «¿Para cuándo?» tras una respuesta propia | El mínimo de tres palabras precede a la comprobación de signos. Al hablar el usuario se vacía la pregunta pendiente. [Clasificador](../../crates/contextcall-core/src/intelligence/interview_engine.rs#L369) · [Estado](../../crates/contextcall-core/src/intelligence/interview_engine.rs#L434) | Puede perder la repregunta aunque se reconozca perfectamente. Dar prioridad a signos, contexto y emisor. |
| «Como te decía…» o pregunta partida | Se aceptan inicios ambiguos y el signo de apertura basta a partir de tres palabras. Cada fragmento final puede iniciar una consulta. [Activación](../../contextcall/src-tauri/src/interview.rs#L340) | Puede gastar una consulta o reemplazar una respuesta en curso. El modelo todavía puede silenciarla con NONE. |
| Cliente declara un riesgo y enseguida aparece otro | El sondeo es de al menos 30 s. En esta configuración, ventana de 60 s. Hay un mínimo de 8 palabras y 30 **bytes** sobre la ventana con etiquetas, y 90 s de espera tras mostrar una sugerencia. [Temporizador](../../contextcall/src-tauri/src/engine.rs#L3736) · [Filtro](../../crates/contextcall-core/src/intelligence/suggestion_engine.rs#L222) · [Registro](../../crates/contextcall-core/src/intelligence/suggestion_engine.rs#L249) | Si sale una tarjeta en t=0 y el riesgo nuevo llega en t=5, las revisiones de t=30 y t=60 pueden descartarlo. En t=90 ya quedó fuera. Es una secuencia posible deducida del código. Conservar eventos pendientes y silenciar por tema. |
| Preguntar manualmente funciona, pero el consejo automático resulta genérico | Ask/Answer consulta la biblioteca por pregunta. El camino automático de Consultant recibe texto reciente, sugerencias anteriores e idioma, sin la misma búsqueda explícita ni objetivo del encargo. Deduplica por igualdad ignorando mayúsculas. [Respuesta](../../contextcall/src-tauri/src/interview.rs#L395) · [Bifurcación](../../contextcall/src-tauri/src/engine.rs#L4165) · [Consejo](../../crates/contextcall-core/src/intelligence/suggestion_engine.rs#L51) | Mantener los hallazgos que nacen de afirmaciones aun sin documentos. Para contrastar un compromiso, adjuntar el pasaje y la versión o formular una pregunta. |
| Reunión en español con perfil inglés | En los ajustes guardados observé FluidAudio v3, en-US, diarización activa, Interview y respuesta automática. El idioma de transcripción también alimenta el prompt, que con inglés fijado exige contestar en inglés. [Configuración](../../contextcall/src-tauri/src/interview.rs#L181) · [Regla](../../crates/contextcall-core/src/intelligence/interview_engine.rs#L182) | Antes de una llamada en español revisar idioma y rol. En Interview se inhiben las sugerencias generales. [Regla de modo](../../crates/contextcall-core/src/settings.rs#L328) |
| Mismo cliente, reunión distinta | Ya hay biblioteca y perfil por proyecto. El perfil guarda rol, motor y opciones de respuesta. El seguimiento usa las etiquetas Candidate e Interviewer incluso cuando lo consume Consultoría. [Perfil](../../crates/contextcall-core/src/settings.rs#L15) · [Etiquetas](../../crates/contextcall-core/src/intelligence/interview_engine.rs#L440) | Separar el proyecto persistente de la intención temporal. Usar «yo», «contraparte» y, solo cuando se sepa, el rol acordado. |

## 2. Pruebas ejecutadas

### Detector con texto limpio

Compilé con Rust la implementación de InterviewTracker extraída del archivo de producción, sustituyendo únicamente el tipo externo de interlocutor por You/Them. Cada fila arranca sin historial. La barra vertical indica fragmentos finalizados consecutivos. El objetivo es el índice en que debería dispararse una sola vez, o 0 para guardar silencio. Son **casos de estrés elegidos a mano**, con etiquetas propuestas para el modo de respuesta automática. No estiman frecuencia en producción ni evalúan las respuestas visibles.

| Grupo | Coincidencias exactas | Qué falló |
|---|---:|---|
| Preguntas cortas ES | 0/6 | Todas quedaron sin señal, incluso con signos. |
| Peticiones ES sin signos | 2/6 | Se perdieron «Platícame…», «Me podrías…», «Nos cuentas…» y «A ver si…». |
| Afirmaciones ES | 2/6 | Cuatro disparos innecesarios antes del filtro del modelo. |
| Fragmentación y emisor ES | 4/6 | Dos preguntas dispararon en ambos fragmentos. |
| Control EN | 5/6 | También se pierde «Why?». |

[Casos](casos.tsv) · [Resultado por caso](resultados.csv) · [Prueba](probar-turnos.py). La selección es deliberadamente difícil. Añadir casos nuevos reservados antes de ajustar reglas para evitar optimizar solo estos ejemplos.

### Voz local en español

Ejecuté el auxiliar instalado de ContextCall en este Mac con 12 frases, dos voces sintéticas de macOS (Paulina y Mónica), 175 palabras por minuto, mono a 16 kHz. Son 24 clips únicos, 148 palabras de referencia por condición, cuatro combinaciones de modelo e indicación de idioma, 96 inferencias medidas. Una pasada tras precalentamiento. Se mide solicitud local hasta resultado incluido el intercambio con el proceso. Se excluyen carga inicial, captura, espera de silencio, unión de cortes, diarización e inferencia del copiloto.

| Modelo e idioma sugerido | WER literal | Mediana | p95 | Tiempo de procesamiento / audio |
|---|---:|---:|---:|---:|
| v3 es | 10/148 = 6,8 % | 43,7 ms | 49,8 ms | 0,0192 |
| Ultra es | 10/148 = 6,8 % | 45,2 ms | 50,9 ms | 0,0197 |
| v3 en | 6,8 % | 44,2 ms | 48,3 ms | 0,0189 |
| Ultra en | 6,8 % | 43,9 ms | 50,3 ms | 0,0194 |

WER suma sustituciones, inserciones y omisiones sobre palabras de referencia. Se ignoran mayúsculas y puntuación, se preservan tildes y cifras. p95 corresponde al valor 23 de 24 ordenados. No atribuir significado a diferencias de unos milisegundos con esta muestra.

- **Breves** · 6 errores en 16 palabras en ambos modelos. «¿Por qué?» apareció como «Porque» y «¿Cuánto cuesta?» como «Quanto cuesta?». Una tilde pesa mucho en esta muestra. Revisar intención y signos aparte.
- **Negocio** · 4/82. Los cuatro errores provienen de escribir quince y trece como 15 y 13 en dos voces. Al aceptar esas dos equivalencias el total global baja a 6/148 (4,1 %). Una cifra equivocada debe seguir siendo un error crítico.
- **Términos en inglés dentro de español** · 0/50. Son solo tres frases por voz, leídas sin ruido. Falta conversación bilingüe espontánea.
- En cada modelo, cambiar la pista de es a en dio texto idéntico en los 24 pares. La aplicación reduce es-MX y es-ES a es. El propio auxiliar explica que el filtro por escritura no separa bien estos idiomas. [Conversión](../../contextcall/src-tauri/src/engine.rs#L620) · [Auxiliar Swift](../../contextcall/src-tauri/helpers/fluidaudio-helper/Sources/contextcall-fluidaudio/main.swift#L105). El idioma sí influye en cómo contesta el copiloto.

El [replay previo del proyecto](../mac-speech-settings.md) reportó **9,0 % Ultra frente a 15,3 % v3** en español latinoamericano, 6,3 puntos menos. Es el indicio más relevante para escoger un candidato en vivo. No repetí ese corpus ni consta allí su tamaño. No combinar esas cifras con este ensayo. La separación de hablantes en español de aquel ejercicio usó voces sintéticas. No hay base para afirmar que Ultra identifique mejor quién habló.

[96 resultados](voz.csv) · [Script de voz](probar-voz.py). Para repetir desde la raíz con Python 3, rustc y, para voz, macOS con el auxiliar, los modelos y las voces instalados, ejecutar en archivos nuevos.

```sh
python3 docs/evaluacion/probar-turnos.py > /tmp/contextcall-turnos.csv
python3 docs/evaluacion/probar-voz.py > /tmp/contextcall-voz.csv
```

El primer script depende de los nombres y límites actuales de las estructuras Rust. Migrarlo a tests del crate al implementar. El segundo puede requerir descargar modelos si no están en caché.

## 3. Qué incorporar de otros proyectos

Revisión de documentación primaria y repositorios públicos. Las capacidades son las declaradas por sus autores. No se instalaron competidores ni se comparó su precisión o rendimiento. Las licencias indicadas corresponden al código publicado en cada enlace, con excepciones señaladas. Verificar aparte los pesos, versiones y servicios antes de integrar. ContextCall usa MIT. Las recomendaciones son de diseño independiente.

### Once aplicaciones relevantes

| Prioridad | Referencia | Qué hace y qué probaría en ContextCall |
|---|---|---|
| P0 | [Minutes Coach](https://github.com/silverstein/minutes/blob/main/docs/coach.md) · [MIT](https://github.com/silverstein/minutes) | Es el referente más cercano a la consultoría que buscamos. Objetivo explícito, modos de descubrimiento, decisión y negociación, una sugerencia con caducidad, pausa y valoración. Adoptar una sola intervención vigente y que la grabación siga si cae el asistente. |
| P0 | [Keet](https://github.com/eeshsaxena/keet) · MIT | Respuesta al terminar de hablar la contraparte, filtro de preguntas y botón manual. Comparar el momento de activación. Su enrutamiento por perfil y búsqueda documental figuran como trabajo futuro. |
| P0 | [Pika](https://github.com/royisme/pikabaka) · AGPL-3.0 | Permite corregir una tarjeta llevando al chat tanto el consejo como la frase que lo provocó. Incorporar «No fue eso» para distinguir error de oído, interpretación o momento. Evitar rellenar cifras con ejemplos. |
| P1 | [Elsewise](https://github.com/btw-team/elsewise) · Apache-2.0 | Sigue subtítulos y usa acciones editables bajo demanda con contexto acotado. Adoptar «Qué falta», «Contrastar con alcance» y «Resumir decisión». Usar subtítulos como comparador opcional donde estén disponibles y autorizados. |
| P1 | [Live Meeting Assistant](https://github.com/tfp24601/live-meeting-assistant) · MIT | Distingue decir, preguntar, dato e idea. Recupera pasajes y cita fuentes. Adoptar la cita y la intención de la tarjeta. Emitir varias cada doce segundos distraería. |
| P1 | [Meetily](https://github.com/Zackriya-Solutions/meetily) · MIT, edición comunitaria | Permite reprocesar audio con otro idioma o modelo. Crear una versión revisada con diferencias visibles. Identificación avanzada y plantillas personalizadas aparecen en Pro. |
| P1 | [ALDA](https://github.com/jamitengola/alda) · MIT | Preparación, objeciones, conversación difícil y seguimiento. Probar una ficha de objetivo antes y pendientes después. Es un prototipo con modo simulado por defecto. |
| P1 | [InterviewCopilot](https://github.com/ukez15/interview-copilot) · MIT | Entrevista simulada y operación local con Whisper y Ollama. Adoptar el ensayo repetible para evaluar perfiles sin esperar la próxima reunión real. |
| P2 | [Ecoute](https://github.com/SevaSk/ecoute) · MIT | Separa micrófono y audio remoto. Usarlo como control de simplicidad para diagnosticar eco y respuestas a uno mismo. Ya distinguimos ambos lados. |
| P2 | [Anarlog](https://github.com/fastrepl/anarlog) · MIT fuera de enterprise | SQLite local, archivos y Markdown exportable. Guardar evidencia portable de cada corrección y enlazarla con la nota, sin migrar el almacenamiento por esta función. |
| P2 | [Cheating Daddy](https://github.com/sohzm/cheating-daddy) · GPL-3.0 | Combina contexto visual y conversación. Evaluar solo una captura iniciada por el usuario al comentar un diagrama. Postergar captura continua por la exposición adicional de información. |

Se excluyen del recuento [Natively](https://github.com/Natively-AI-assistant/natively-cluely-ai-assistant) y [Screenpipe](https://github.com/screenpipe/screenpipe), que describen sus aplicaciones como código disponible con condiciones propias. La visibilidad del repositorio no garantiza que sea open source.

### Componentes técnicos que sí ameritan un experimento

| Referencia | Hipótesis verificable y coste |
|---|---|
| [FluidAudio](https://github.com/FluidInference/FluidAudio) y [Parakeet v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) | Menor coste por integración existente. Comparar v3 y Ultra en el mismo flujo. Conservar inglés como control independiente. |
| [Smart Turn](https://github.com/pipecat-ai/smart-turn) | Usa prosodia de hasta ocho segundos de audio después de una pausa y declara soporte de español. Comparar primero una espera adaptativa sencilla y después este modelo si persisten cortes. Medir también turnos que finaliza tarde. |
| [Whisper-Streaming](https://github.com/ufal/whisper_streaming) y [WhisperLiveKit](https://github.com/QuentinFuxa/WhisperLiveKit) | Confirmar el prefijo que coincide entre dos decodificaciones y mostrar el resto como provisional. Probar contexto terminológico en motores compatibles. Coste de cálculo y espera adicional. |
| [Whisper.cpp](https://github.com/ggml-org/whisper.cpp), [Whisper large-v3-turbo](https://huggingface.co/openai/whisper-large-v3-turbo) y [WhisperX](https://github.com/m-bain/whisperX) | Usar Whisper como control independiente sobre audio largo. Evaluar alineación palabra a palabra y diarización de WhisperX para auditoría posterior. Medir memoria, compatibilidad y errores en simultáneos antes de incluirlo en escritorio. |
| [Qwen3-ASR 0.6B](https://huggingface.co/Qwen/Qwen3-ASR-0.6B) | Candidato adicional si quedan errores en habla mixta. Declara español y streaming. No se verificaron velocidad en este Mac ni compatibilidad con el auxiliar. |
| [LiveKit turn detector](https://huggingface.co/livekit/turn-detector) | Comparador de final de turno basado en texto y contexto multilingüe. Tiene licencia de modelo propia. Postergar integración hasta medir la alternativa acústica. |

La [segmentación](../../crates/contextcall-core/src/transcription/vad.rs) corta normalmente a los tres segundos en FluidAudio y ya existe [unión de bordes](../../crates/contextcall-core/src/transcription/fluid_audio.rs#L502). **Final de segmento, texto estable y fin de intervención deben tratarse por separado.** Mostrar texto rápido, permitir que cambie su cola y generar la tarjeta al cerrar la intención. Una pausa antes de «pero solo si…» no debería producir una respuesta definitiva.

## 4. Triage de implementación

Orden sugerido por impacto en la llamada, solidez de la evidencia y dependencia. Tamaños relativos S, M y L para cambios acotados, transversales o con integración nueva. Los umbrales son propuestas para decidir, no resultados observados.

| Orden | Trabajo y tamaño | Criterio de salida propuesto |
|---|---|---|
| P0.1 | **Trazabilidad y repetición** · M. Registrar localmente tiempos de voz, texto estable, hablante, causa del disparo o silencio, inicio de inferencia, primera frase visible y descarte. Permitir marcar «aquí falló». | Cada evento se explica como silencio deliberado, filtro, espera, error, sustitución o tarjeta. Sin contenido sensible en logs por defecto. Repetir entradas sin llamar al modelo para probar reglas. |
| P0.2 | **Repreguntas y fin de turno** · M. Evaluar signos antes del mínimo, incluir peticiones indirectas, distinguir «como» y «cómo», combinar cortes del mismo hablante y cancelar respuestas obsoletas. Mantener Answer manual. | Resolver los casos señalados y medir en muestra reservada. Meta de ≥90 % de preguntas dirigidas atendidas y ≤5 % de disparos en afirmaciones de control. Cero dobles en los casos partidos. |
| P0.3 | **Idioma por reunión** · S/M. En la entrada mostrar rol, idioma de escucha y de respuesta en una línea. Heredar del proyecto, permitir excepción temporal y ofrecer Ultra en español si está disponible. | Una llamada en español puede recibir ayuda en inglés y viceversa. Al terminar vuelve el perfil original. No cambiar motor ni descargar pesos sin visibilidad. |
| P0.4 | **Consultoría oportuna** · M. Evaluar un evento al cerrar el turno, conservar el sondeo como respaldo y sustituir la espera global por deduplicación de asunto, estado y evidencia. | En la secuencia de dos riesgos aparece el segundo a tiempo. Una reformulación no se repite. Si se resuelve, se retira. El silencio del modelo se distingue de un fallo técnico. |
| P1.1 | **Objetivo y evidencia** · M. Compartir búsqueda acotada al proyecto entre Ask y Consultant cuando haga falta contrastar un dato. Guardar minuto y pasaje, indicar inferencias y permitir corrección. | Cero cruces entre clientes en pruebas con documentos contradictorios. Si falta fuente, preguntar. Ninguna cita inventada. |
| P1.2 | **Calidad ES y recuperación** · M/L. Glosario de nombres, productos y siglas por cliente, revisión de fragmentos inciertos con más contexto y segunda pasada opcional. | Reducir ≥20 % relativo los errores en términos críticos sobre muestra reservada sin introducir falsas sustituciones. Conservar original, marcas de tiempo y correcciones manuales. |
| P1.3 | **Perfiles por objetivo** · M. Empezar con entrevista, descubrimiento y decisión. Recoger útil, tarde, incorrecta, repetida y faltó ayuda. | Comparación ciega por reunión frente a los perfiles actuales. Aumentar utilidad sin elevar interrupciones por diez minutos. |
| P2 | **Más motores, captura visual, subtítulos externos y más perfiles** · L. Activar cada línea solo si resuelve una clase de fallo persistente. | Exigir evidencia incremental de calidad, latencia o cobertura y coste asumible en equipo destino. |

## 5. Cómo deberían funcionar los perfiles

Proyecto fija fuentes permitidas, terminología, contexto y valores predeterminados. La reunión elige **rol, objetivo y frecuencia**. La pantalla inicial puede mostrar «Consultoría · Acordar responsable y fecha · ES → ES» con una opción para modificar. Evitar obligar al usuario a editar instrucciones largas.

| Perfil | Señal que importa | Ayuda visible | Cuándo callar |
|---|---|---|---|
| Entrevista como candidato | Pregunta dirigida, repregunta o petición de ejemplo | Una frase para arrancar y dos puntos vinculados a experiencia real. Si falta el dato, indicarlo. | Introducción de la compañía o pregunta a otro participante. |
| Entrevista como entrevistador | Respuesta vaga, evidencia pendiente en la guía | «¿Qué parte decidiste tú y qué cambió después?» | Si el candidato aún desarrolla el ejemplo. Evitar puntuar personalidad. |
| Consultoría de descubrimiento | Dolor sin magnitud, excepción, contradicción o dependencia | «¿Cuántos casos entran por semana y cuánto tarda resolverlos?» | Si la magnitud ya está en la conversación o el cliente sigue explicando. |
| Comité de decisión | Propuesta que parece acuerdo sin autoridad, fecha o condición | «¿Quién puede aprobarlo y para cuándo?» con el minuto de la propuesta. | Si ya hay acuerdo explícito y dueño. Registrar en segundo plano. |
| Revisión técnica o incidente | Hipótesis tratada como certeza, cambio sin validación | «¿Qué medición confirmaría la causa y cómo revertimos?» | Si ya se está ejecutando la validación. |
| Venta o negociación | Objeción, concesión o condición de compra | Pregunta de aclaración y límite comercial documentado, si existe. | Evitar prometer plazos, precios o descuentos sin evidencia. |
| 1:1 o acompañamiento | Petición explícita de reflexión o cierre | Ayuda bajo demanda y acuerdos al final. | Silencio como predeterminado durante la conversación. |

**Caso de aceptación común** · El cliente dice «Salimos el viernes si Legal firma». En entrevista, esperar una pregunta. En descubrimiento, preguntar qué suele retrasar esa firma. En comité, señalar que el viernes es condicional y pedir responsable. Si añade «Ana ya consiguió la firma», retirar la advertencia y registrar lo dicho como declaración del cliente. No elevarlo a verificación documental. Si Ana solo dijo «lo voy a revisar», mantener la dependencia.

## 6. Evaluación continua y decisión de lanzamiento

1. **Muestra inicial propuesta** · 24 extractos autorizados o representados por voluntarios, de cinco minutos cada uno. Cruzar cuatro situaciones (entrevista, descubrimiento, decisión, charla sin intervención) con tres condiciones (español latinoamericano, inglés, mezcla) y dos repeticiones con hablantes distintos. Incluir México y otros acentos, interrupciones, audio remoto comprimido, eco, siglas, importes, negaciones y fechas rectificadas. Reservar una repetición de cada celda para validación. Ampliar si los intervalos son inconcluyentes.
2. **Referencia humana** · Dos evaluadores anotan quién habló, palabras críticas, fin de turno, ayuda aceptable, momento límite y cuándo callar. Resolver desacuerdos antes de comparar. Incluir oportunidades perdidas aunque no exista tarjeta que valorar. Conservar audio solo con autorización y plazo definido.
3. **Aislar causas** · Ejecutar primero los perfiles con texto corregido, después con texto real del motor, finalmente con audio reproducido a velocidad normal por el flujo de captura. Mantener modelo generativo, biblioteca y parámetros estables. Repetir tres veces los casos con generación. Comparar en orden aleatorio sin mostrar la variante.
4. **Comparación de voz** · A, v3 actual. B, Ultra en idénticas condiciones. C, ganador con cierre adaptativo. D, Whisper con contexto largo como revisión posterior. Separar resultados por idioma, hablante y ruido. Usar [CIEMPIESS Light](https://huggingface.co/datasets/ciempiess/ciempiess_light) para conversación radiofónica mexicana y [VoxPopuli](https://huggingface.co/datasets/facebook/voxpopuli) para español parlamentario si sus condiciones de uso lo permiten. [FLEURS](https://huggingface.co/datasets/google/fleurs) sirve de control de lectura. Ninguno sustituye las reuniones.
5. **Medición** · Publicar WER literal y normalizado, exactitud de nombres, cifras, negaciones y condiciones, tasa de error de diarización con solapes y confusión yo/otros. Medir p50 y p95 desde fin real de turno hasta texto estable y primera frase útil, tiempo de proceso/audio, memoria y batería. Separar arranque, régimen estable y llamada larga.
6. **Decisión** · Métrica principal = oportunidades con ayuda correcta y a tiempo / oportunidades anotadas. Acompañarla de tarjetas inútiles por diez minutos, duplicados, respuestas tardías y compromisos inventados. Una tarjeta solo cuenta una vez. Objetivo inicial de p95 ≤3 s en respuestas breves y ≤6 s en alertas, condicionado a que aún sean pertinentes. Comparar diferencias pareadas por reunión con intervalos de confianza, sin tratar fragmentos como reuniones independientes. Exigir cero compromisos inventados y cero cruces de proyecto en el conjunto de validación. No promover una variante si empeora el inglés o la carga de interrupciones de forma relevante.

**Primera entrega recomendada** · Instrumentación mínima, repreguntas breves, idioma temporal y prueba de dos riesgos seguidos. A partir de ahí, decidir con los mismos audios cuánto valor aporta cambiar la transcripción y cuánto aporta cambiar la política de intervención.
