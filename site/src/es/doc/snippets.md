---
title: Fragmentos de texto
description: Cómo guardar frases de uso frecuente e insertarlas desde el menú de emoji o con un atajo de teclado.
---
# Fragmentos de texto

Un fragmento de texto (snippet) es un texto guardado previamente, pensado para acelerar la escritura de frases que repites todo el tiempo.

En Tecloid puedes crear una o varias páginas de frases en tu mapa de teclas dentro del menú de [Acciones rápidas](./quick-actions) y luego elegir un fragmento para pegarlo directamente en cualquier ventana de aplicación. El mapa de teclas [Left Hand Control](./lhc) también incluye una página de fragmentos de ejemplo que puedes usar como inspiración para armar la tuya.

Por ejemplo, en lugar de escribirle a tu agente de IA una y otra vez «Continúa desde donde te quedaste» o «Adelante con todo lo que propusiste», simplemente guarda esas frases e insértalas en un par de pulsaciones.

## ¿Por qué usar fragmentos de texto?

Los fragmentos suelen ser bastante cortos —50 caracteres o menos—, por lo que puede parecer que no ahorran mucho tiempo y que da igual escribirlos a mano. Sin embargo, incluso para frases cortas, hay razones de peso para usarlos:

- **Menos fatiga.** Lo que desgasta no es solo pensar y teclear: es la fricción. Repetir una y otra vez lo mismo cuando *sabes* que podría ser más sencillo consume energía y quita el gusto por trabajar. Convertir incluso una frase corta como «Continúa» en un fragmento reduce esa fatiga y te da una pequeña satisfacción por optimizar tu flujo de trabajo
- **Sin desplazamientos innecesarios de la mano.** Escribir incluso una palabra corta implica quitar la mano derecha del mouse para llevarla al teclado, lo que añade movimientos inútiles. Un fragmento se puede abrir e insertar por completo con la mano izquierda
- **Mejor que mantener skills de IA para prompts diminutos.** Con la IA repites constantemente prompts como «Continúa», «Adelante con todo lo que recomiendas» y otros pequeños fragmentos de instrucciones. Escribir una skill formal para cada uno es excesivo: hay que mantenerla, queda desactualizada y sincronizar skills entre varios agentes de IA es un fastidio. Los fragmentos funcionan mucho mejor aquí: no están atados a ningún agente de IA concreto y, cada vez que insertas uno, ves el texto exacto y puedes ajustarlo al vuelo

## Crea tu propia página de fragmentos

1. Abre tu mapa de teclas para editarlo y ve a la pestaña **Acciones rápidas**
2. Crea una página —por ejemplo, «Respuestas a clientes»— y escribe una frase por celda
3. Asigna un atajo para abrir esa página en [Reglas](./rules). En la categoría **Tecloid**, elige **Mostrar página N del menú de acciones rápidas**, donde `N` es el número de tu página
4. Coloca el cursor en cualquier campo de texto, pulsa tu atajo y elige una celda. Tecloid insertará la frase directamente en el campo original

## Cómo elegir tus frases

Presta atención a tus propios hábitos a lo largo de una jornada laboral: enseguida notarás frases que repites todos los días o todas las semanas.

También puede que descubras partes de tu flujo de trabajo que puedes estandarizar alrededor de fragmentos.

Fíjate en lo que escribes en:

- Gestores de tareas como Jira, Confluence, Linear y similares
- Conversaciones con agentes de IA
- Chats de equipo
- Mensajes a clientes
- Herramientas como Git

Si no se te ocurre nada enseguida, echa un vistazo a los ejemplos de abajo.

## Ejemplos de fragmentos

Aquí tienes algunas ideas iniciales: elige las que encajen contigo o úsalas como inspiración para tu propia lista.

### Prompts para agentes de IA

- Continúa desde donde te quedaste
- Adelante con todo lo que propusiste
- Corrige todo
- Profundiza más y dame una respuesta detallada con enlaces a fuentes
- Guarda esto en memoria
- Dame un resumen breve
- Corrige erratas y errores de gramática, sintaxis y puntuación. No cambies el sentido, la elección de palabras ni el tono
- Antes de empezar, hazme preguntas aclaratorias si algo no queda claro

En lugar de crear skills completas para tareas o subtareas recurrentes, puedes crear fragmentos. Por ejemplo, quienes desarrollan software pueden tener a mano un par de prompts rápidos de auditoría de código:

- Audita este código en busca de problemas de calidad: duplicación, god objects, responsabilidades excesivas en componentes, incumplimientos de estilo y problemas similares
- Audita este código en busca de errores: mal manejo de casos límite, manejo deficiente de errores, condiciones de carrera y problemas de asincronía

### Fragmentos para desarrolladores y administradores de sistemas

- // TODO:
- // FIXME:
- npm run dev (o cualquier comando que ejecutes constantemente)
- docker compose down && docker compose up
- ~/cleanup.sh — la ruta a un script de limpieza que sueles pegar en la terminal

Si todavía escribes código a mano, también puedes guardar fragmentos para bloques `if/else`, sentencias `switch`, bucles `for`, etc.

### Mensajes de commit en Git

Si trabajas solo en un repositorio, rara vez volverás a leer descripciones antiguas de commits, así que hay pocos motivos para escribir ensayos. Un truco sencillo es usar un solo verbo en infinitivo en inglés:

- Add — cuando agregaste algo
- Fix — cuando corregiste algo
- Change — cuando cambiaste algo
- Refactor — cuando refactorizaste código
- Test — cuando agregaste, quitaste o actualizaste pruebas
- Doc — cuando trabajaste en documentación
- Delete — cuando eliminaste algo

### Respuestas rápidas para clientes y chats de equipo

- Te devuelvo la llamada
- ¡Gracias!
- ¡Buenos días, equipo!
- Lo vemos en la reunión
- Estimados colegas
- Listo, por favor revisa
- ¿Podrías por favor
- Disculpa las molestias
- Saludos cordiales
- Quedo atento a tu respuesta
- Dame un par de minutos, enseguida te respondo

Además, si usas distintas firmas de correo según a quién escribas, guarda cada firma como un fragmento.

### Frases para asistentes y secretarios

- Recibido, me pongo con ello
- Lo estoy revisando, enseguida te aviso
- Recordatorio: la reunión empieza en 15 minutos
- El documento está listo, te lo envío para aprobación
- Llamaron y pidieron que devuelvas la llamada; era...
- Por favor confirma si este horario te funciona

### Frases para hombres al escribirle a su esposa

- Compra pan de camino a casa
- Pon a hacer el café
- Salgo del trabajo en 5 minutos
- Te quiero 😘
- Te devuelvo la llamada 😗
- Reserva una mesa para esta noche en
- Recoge al niño de la guardería (mejor usar el nombre de tu hijo o hija)

### Frases para mujeres al escribirle a su esposo

- Claro, cariño
- Como tú digas, amor
- Voy a pasar por el súper después del trabajo, ¿necesitas algo?
- Llámame al almuerzo si tienes un momento
- Te quiero 😘
- Salgo del trabajo en 5 minutos
- Reservé una mesa en
- Yo recojo al niño de la guardería (mejor usar el nombre de tu hijo o hija)

### Sitios web y redes sociales

Algunas ideas más:

- Guarda tus datos personales como fragmentos para formularios web: nombre completo, dirección, teléfono, correo electrónico
- En LinkedIn, guarda la palabra `Interested` para responder a publicaciones con `#we_are_hiring`
- Si tienes un blog, guarda el pie de tus publicaciones para no volver a escribirlo cada vez
- Guarda tus hashtags habituales en un solo fragmento y borra los que no necesites antes de publicar
- Si publicas precios o tipos de cambio con regularidad, guarda una plantilla de publicación y solo reemplaza los números actualizados
- Puedes hacer lo mismo con cualquier otro anuncio o publicación recurrente
