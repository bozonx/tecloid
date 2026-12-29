---
title: MarkEmo
description: Cómo usa Ivan Key los emojis para anotar borradores durante la revisión y para organizar listas de tareas.
---
# MarkEmo

**MarkEmo** es un método de marcado semántico para textos y listas de tareas creado por Ivan Key. Utiliza [Tecloid](./about) y la [primera página del menú de emojis](./lhc#emoji-menu) del mapa de teclas Left Hand Control. Funciona igual de bien en archivos Markdown simples que en herramientas en línea (SaaS) para redacción, notas y tareas.

Para quién es este método:

- Quienes trabajan intensivamente con textos
- Quienes llevan listas de tareas
- Quienes gestionan proyectos personales

## El problema de fondo

El problema principal es la falta de marcado semántico para bloques de texto mientras un borrador está en curso, junto con una semántica débil en las listas de tareas, lo que vuelve difíciles de revisar y gestionar las listas extensas.

### Faltan marcadores semánticos al trabajar con texto

Hoy en día muchos profesionales escriben en Markdown, y con buena razón: es portable, estandarizado, fácil de leer para personas, scripts e IA, e ideal para Git. Sin embargo, el Markdown estándar no ofrece ningún marcado semántico integrado, ni siquiera resaltado de color. Las aplicaciones comerciales SaaS de escritura y notas sí ofrecen formatos más ricos, incluido el resaltado en colores.

Markdown solo ofrece formato pensado para el documento *terminado* —**negrita**, *cursiva* o `código en línea`—, no para el proceso de escribirlo.

Mientras trabajas activamente en un borrador necesitas marcadores que destaquen visualmente para detectarlos al leer por encima. En un ciclo habitual de revisión y edición, por ejemplo, ayuda muchísimo señalar los puntos problemáticos durante la revisión para saltar directo a ellos al editar.

### El problema de la portabilidad

Claro que puedes instalar complementos en el editor para ampliar Markdown hasta que se parezca más a una aplicación SaaS comercial. El inconveniente es que pierdes portabilidad, y editar el Markdown sin procesar se vuelve engorroso por todo el HTML personalizado que inyectan esos complementos.

Con las herramientas SaaS, los documentos directamente no son portables: usan su propio formato propietario y solo te permiten exportar a otro formato.

### Semántica débil en las listas de tareas

La mayoría de las aplicaciones de gestión de tareas te permiten etiquetar tareas con colores, etiquetas o insignias de proyecto. Eso resulta muy útil si vives dentro de un servicio en línea. Si guardas tus tareas en archivos Markdown, no cuentas con nada de eso. E incluso dentro de las aplicaciones SaaS, la semántica suele quedarse corta.

## Por qué importa la semántica

El marcado semántico en el texto te aporta:

- Significado claro que todo el equipo entiende. En MarkEmo los emojis se interpretan sin ambigüedad, a diferencia del resaltado de color, donde un solo color puede significar demasiadas cosas. Por ejemplo, ¿qué significa un texto resaltado en amarillo? ¿Es un punto clave, una advertencia sobre un problema o simplemente algo que hay que revisar dos veces?
- Navegación rápida a lo largo de varias rondas de revisión y edición. Quieres saltar directamente a los puntos problemáticos, y marcar *distintos* problemas de formas distintas para evitar confusiones. Datos faltantes, un párrafo para recortar y una sección para reformular son cosas muy diferentes.
- Progreso visible. Marcar los párrafos o encabezados terminados como listos muestra cuánto has avanzado y da una buena dosis de satisfacción al ir cerrando un texto.

El marcado semántico en las listas de tareas te aporta:

- Lectura instantánea de un vistazo: distingues al momento qué tipo de tarea es cada elemento sin releer toda la lista
- Características claras de cada tarea: orientada a objetivos, rápida y sencilla, pesada y exigente, etc.
- Agrupación sencilla por lotes. Puedes despachar todas las revisiones de documentos de una sola vez, o resolver búsquedas rápidas y mensajes mientras tomas un café

Así que te presento 🥳:

## El método MarkEmo

La idea central es usar **emojis de colores** para destacar partes de un texto que requieren atención y para marcar tareas en tus listas. El marcado es *semántico*: cada emoji aporta un significado concreto al bloque de texto o a la tarea a la que acompaña.

A diferencia del resaltado con color —donde te limitas a unos pocos colores básicos con significados difusos—, MarkEmo te ofrece 15 marcadores semánticos con significados claros.

::: tip 😉
Si la introducción hizo que sonara complicado, no te preocupes: en realidad es facilísimo. Todo el método se reduce a usar 15 emojis.
:::

## Por qué funciona tan bien

- Funciona en todas partes —en cualquier editor y servicio en línea, en cualquier sistema operativo— y se traslada limpiamente entre herramientas y documentos porque son simplemente emojis. No hay nada que instalar.
- No requiere extensiones de Markdown ni complementos para el editor
- Son solo 15 marcadores semánticos, todos lo bastante intuitivos como para no necesitar una leyenda larga ni reuniones de equipo para acordar qué significan
- Las listas de tareas grandes se vuelven notablemente más fáciles de manejar
- Como los emojis tienen color, saltan a la vista en la página. No tienes que forzar la vista para encontrar pasajes marcados en un borrador, y puedes recorrer y agrupar listas de tareas por tipo en segundos
- Insertar emojis es muy cómodo a través del menú de emojis de [Tecloid](./about), tanto con el teclado como con el mouse. Si usas el mapa de teclas LHC, la [página del menú](./lhc#emoji-menu) de MarkEmo ya viene integrada, sin necesidad de configuración manual

## Emojis semánticos {#semantic-emoji}

Aquí están los 15 emojis y su significado. Algunos tienen un significado ligeramente distinto en listas de tareas que en textos.

| Emoji | Significado en listas de tareas | Significado en textos |
| --- | --- | --- |
| ‼️ | Una tarea para mantener en el radar, o una tarea que ha encontrado un problema | Señala que algo anda mal en este bloque de texto |
| ❓ | Requiere aclaración de colegas, dirección o clientes, o directamente no queda claro en qué consiste la tarea | Al mirar este pasaje solo piensas «¿WTF?!» y te dan ganas de poner tres seguidos: ❓❓❓ |
| ❌ | Cancelada, rechazada o ya no relevante | Un párrafo o pasaje para recortar, fusionar en otro sitio o eliminar por redundante o duplicado |
| ✅ | Tarea o grupo de tareas completado | Revisado, verificado y listo para publicar |
| ℹ️ | Hay que buscar información antes de poder hacer la tarea | Hay que verificar datos, reunir más información o añadir un enlace |
| 👀 | Conviene revisarlo (por ejemplo, documentos) | Un pasaje que conviene releer o reformular |
| ⏩ | Tarea en curso | — |
| 💪 | Tarea pesada y exigente | — |
| 🪶 | Tarea rápida y sencilla | — |
| ☕ | Algo que puedes hacer tomando un café o almorzando, o una reunión | — |
| ⏰ (o ⚡) | Tiene fecha/hora específica o es urgente | — |
| 🎯 | Tarea orientada a objetivos que hace avanzar las metas principales de un proyecto o de tu vida | — |
| ☝️ | Foco del día o foco de una lista de tareas específica | Punto clave que hay que mantener en foco |
| ⬆️, ⬇️ | — | Párrafos que deberían moverse más arriba o más abajo |

::: warning ☝️
No hace falta memorizar estos significados. Ya son bastante universales: basta con repasar la tabla una vez para calibrar tu interpretación de cada símbolo.
:::

::: tip 💡
Puedes combinar más de un emoji, sobre todo en tareas. Una tarea bien podría verse como `⏩☕ℹ️`: adivina qué significa 😉
:::

## Cómo trabajar de forma eficaz con listas de tareas

Hablemos de gestión moderna de tareas: tanto de MarkEmo como de algunos hábitos complementarios que encajan muy bien con él.

### El problema de etiquetar tareas como «importantes»

Los sistemas antiguos de productividad se apoyaban mucho en la palabra «importante», pero te sugiero descartarla: crea una barrera psicológica. Dividir las tareas en «importantes» y «no importantes» también resulta extraño: ¿qué se supone que debes hacer con las no importantes? ¿Por qué están siquiera en la lista? ¿Puedes simplemente borrarlas?

Esa división solo tiene sentido cuando manejas una lista pequeña para un único proyecto. En cuanto un proyecto crece a cientos de tareas, se desmorona. En lugar de marcar tareas individuales por importancia, mantén *varias* listas.

Si trabajas en un proyecto personal —y probablemente usando archivos Markdown—, conserva tu lista activa principal en un solo archivo, como `PLAN.md`, aunque se haga largo. Pon el resto en `backlog.md`, y opcionalmente separa `ideas.md` si el backlog crece demasiado.

De vez en cuando, mueve las tareas e ideas estancadas del archivo principal a los otros. Mueve únicamente lo que esté de verdad inactivo y sea seguro aparcar en el backlog y olvidar, ya que probablemente no abrirás el backlog muy a menudo. Aun así, revísalo de vez en cuando: a veces una tarea antigua vuelve a cobrar relevancia y regresa al plan principal, mientras que otras pueden eliminarse sin más.

De este modo, las tareas activas permanecen en primer plano, puedes gestionar un gran volumen de trabajo y no tienes que borrar ideas aplazadas por miedo a perderlas. Funciona de forma muy parecida a la memoria humana: la memoria de trabajo guarda lo que requiere atención ahora mismo, y todo lo demás pasa al almacenamiento a largo plazo.

Por regla general, las listas de backlog e ideas no necesitan semántica: puedes quitar los emojis al sacar tareas de tu lista principal.

En la lista principal, en cambio, la semántica brilla. Una vez que has repartido las tareas entre archivos, todo lo que está en tu lista principal ya es activo y relevante. No necesitas etiquetas adicionales de «importancia»; en su lugar, marca las tareas por *tipo* y *grupo*.

### Semántica principal y tipos de tareas

- 🎯: tareas orientadas a objetivos, las que impulsan directamente tus metas principales, para no ahogarte en tareas rutinarias. No se trata de etiquetarlas como «importantes», sino de identificar qué mueve realmente la aguja entre un montón de tareas
- ☝️: tareas en foco dentro de una lista. No siempre necesitas este marcador si simplemente arrastras tus tareas prioritarias a la parte superior de la lista
- ⏩: tareas en curso. Incluso puedes apilar dos o tres (`⏩⏩⏩`) para mostrar impulso en una tarea o un bloque de tareas
- 💪: tareas exigentes que conviene abordar con la mente fresca, normalmente por la mañana. Ten cuidado de no abusar de esta marca o crearás un bloqueo mental: divide las tareas difíciles en partes más pequeñas. Reserva este marcador para trabajo que de verdad requiere concentración profunda y el entorno adecuado: silencio y mente despejada
- ⏰ (o ⚡): cualquier cosa con fecha o plazo, para que se mantenga visible y no se te escape
- ‼️: no es una insignia de «importancia», sino un marcador de *atención*. Úsalo para tareas que debes vigilar de cerca o para señalar un problema, como una tarea bloqueada

### Agrupar tareas por lotes

Agrupar te permite despachar varias tareas del mismo tipo en una sola sesión:

- ℹ️: haz todas tus tareas de investigación o búsqueda en un solo lote
- 👀: revisa documentos, proyectos o enlaces de una sola sentada
- ☕: resuelve tareas ligeras desde el teléfono durante el café o el almuerzo: búsquedas rápidas, ordenar listas de tareas, responder a alguien, reservar una mesa, hacer un pedido, etc.
- 🪶: liquida un puñado de tareas fáciles y rápidas en una sola pasada

::: tip 💡 ¿Qué hacer con las tareas terminadas o canceladas?
Hay dos buenos enfoques:

1. Eliminarlas en cuanto estén hechas
2. Dejar todo —tanto las tareas ✅ completadas como las ❌ canceladas— hasta el final del día. Eso te permite hacer una breve retrospectiva nocturna, ver qué tan efectivo fue el día y planificar mejor el siguiente. También es una buena forma de celebrar pequeños logros, reconocerte el esfuerzo y llevarte un pequeño golpe de dopamina cuando por fin limpias la lista

¿Y qué pasa con las tareas terminadas en un proyecto?

- Si trabajas en equipo usando un gestor de tareas SaaS, déjalas tal cual. Las tareas completadas no estorban, y bien llevadas pueden ayudarte más adelante al buscar en el archivo
- En cambio, para un proyecto personal en archivos Markdown, casi nunca necesitarás rebuscar entre tareas archivadas, así que bórralas sin más. Mantiene más limpia la búsqueda del proyecto y confunde menos a los agentes de IA
:::

## Cómo trabajar de forma eficaz con textos

Preparar un texto para publicarlo exige una fase larga de redacción y revisión, y ahí es donde los marcadores semánticos realmente rinden frutos:

- Mientras escribes, marca las ideas clave («faros») que anclan cada sección (en MarkEmo es ☝️, aunque el resaltado de color también sirve)
- Mientras revisas, señala los puntos problemáticos *sin* detenerte a editarlos, para no romper tu flujo de lectura
- Mientras editas, salta directamente a los puntos marcados y trabaja sobre ellos
- A medida que las secciones van tomando forma, marca las partes terminadas con ✅

### La IA puede ayudar, pero no hará el trabajo por ti

A estas alturas, creo que la mayoría ya se ha dado cuenta de que, por mucho que los proveedores de IA vendan el sueño, la IA es una herramienta de automatización, no un reemplazo para una persona. Cualquiera que publique textos sabe que los LLM son malos escritores: el resultado no está listo para publicarse, pierden de vista lo que de verdad importa, ponen el énfasis en los lugares equivocados, generan contenido genérico de relleno y escriben de forma enredada que solo parece pulida a primera vista.

Así que el proceso clásico de escritura no se ha ido a ningún lado: escribir, revisar, corregir en varias rondas y luego hacer un pulido final.

La IA brilla al principio —esbozando una estructura y reuniendo datos— y al final, atrapando erratas y puliendo el formato. También es excelente para tareas rutinarias como reordenar bloques, enlazar documentos entre sí y detectar vacíos lógicos. Pero no puedes entregarle todo el borrador a la IA; sigues teniendo que escribirlo tú mismo, a la manera tradicional, anterior a la IA.

### Mantén en foco los puntos clave

A muchos redactores les cuesta mantener el foco mientras escriben y terminan desviándose por las ramas. Lo peor es que esas digresiones a veces están bien escritas, pero no encajan en la estructura y toca recortarlas.

Para evitarlo, marca tu idea clave:

- Con resaltado de color, si tu editor lo permite
- O colocando `☝️` justo antes de la idea o palabra clave
- O rodeándola: `☝️idea clave☝️`

Durante las primeras revisiones, estos marcadores te ayudan a evaluar si el texto mantiene el foco. Cuando termines, simplemente los quitas.

::: info ℹ️
Conceptualmente, estos marcadores funcionan como «faros». No usamos el emoji real del faro (`🛙`) porque no destaca ni de lejos tan bien como `☝️`.
:::

### Anota mientras revisas

La trampa de editar mientras revisas es que te saca del modo lectura y arruina tu concentración. En lugar de eso, separa estrictamente ambas etapas: durante la revisión no hagas *ningún* cambio, solo coloca marcadores en los puntos problemáticos para volver a ellos rápidamente durante la edición.

Usa los símbolos de la tabla [anterior](#semantic-emoji). Ya cubrimos `☝️`, y la tabla explica `❓`, `‼️`, `✅` e `ℹ️` con suficiente claridad. Aquí va un poco más sobre el resto:

- ❌: úsalo durante la revisión para párrafos redundantes, que repiten algo ya dicho en otra parte o que conviene desarmar e integrar en otras secciones. En fases tempranas de un borrador, puedes pedirle a la IA que absorba o redistribuya todos los párrafos ❌ en un solo prompt, y luego revisar el diff para asegurarte de que todo quedó en el lugar correcto
- 👀: marca párrafos o encabezados a los que quieras volver más tarde. Quizá necesiten un par de ojos frescos, un ajuste de concisión o una reformulación: nada gravemente roto, solo aún sin terminar. La IA también puede ayudar aquí, sobre todo proponiendo redacciones alternativas
- ⬆️ y ⬇️: señala rápido un párrafo que se siente fuera de lugar y debería ir más arriba o más abajo. La IA es genial para esto: puede encontrar el sitio adecuado y suavizar las transiciones arriba y abajo, y puedes procesar varios movimientos en un solo prompt. Como siempre, revisa el diff después

::: tip 💡 Superpoder con IA
Como seguramente ya notaste, estos emojis no son solo marcadores para ti y tus compañeros: también son marcadores para tu agente de IA. Puedes pedirle que aborde toda una categoría de pendientes a la vez, como investigar datos para todos los puntos marcados con `ℹ️`.

Y cuando estés cerrando un texto, los únicos símbolos que normalmente quedarán serán `✅` y `☝️`. Solo pídele a tu agente de IA que los limpie: «Elimina los emojis ✅ y ☝️ del texto. No hagas ningún otro cambio.»
:::

## Qué más ayuda con textos y listas

- Como ya se mencionó, si tu editor tiene un complemento de resaltado de color, puede seguir siendo útil, aunque con emojis lo necesitarás mucho menos
- Recomiendo mucho usar editores o complementos que te permitan arrastrar y soltar bloques de texto y elementos de listas con el mouse
- No olvides las prácticas macros de edición de texto integradas en el mapa de teclas [LHC](./lhc)

Con ese conjunto de herramientas más los emojis, puedes trabajar de forma eficaz en casi cualquier texto y gestionar proyectos personales, incluso grandes y complejos.

Si alguna vez sientes que te falta semántica, puedes crear otra página de emojis. Solo ten en cuenta que si hay demasiados significados acabarás perdiéndote entre ellos y se anulará todo el beneficio de usar emojis.

También puedes sustituir emojis de la lista principal si hay algunos que no usas. Por ejemplo, si no necesitas ☕, puedes cambiarlo por 🏙️ o 🖼️: en listas de tareas podría indicar recados que hacer en la ciudad, y en textos, el lugar donde insertar una imagen.

El resto de consejos tiene que ver sobre todo con trabajar con IA al escribir, lo cual es historia para otro día. Solo mantén la cabeza clara: deja que la IA se encargue del trabajo rutinario y quédate tú con la creatividad.
