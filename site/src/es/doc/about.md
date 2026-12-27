---
title: Acerca de Tecloid
description: Características, filosofía, objetivos y principios de seguridad del mapeador de teclado Tecloid.
---
# Acerca de Tecloid

Tecloid es un mapeador de teclado para reasignar teclas, escribir caracteres, emoji y fragmentos de texto, y ejecutar macros y acciones al pulsar teclas.

Aspectos destacados:

- Tecloid cuenta con interfaz gráfica y funciona en Linux y Windows (el soporte para macOS está previsto)
- Te permite crear mapas de teclas multiplataforma para tener la misma experiencia en distintas computadoras y sistemas operativos
- Los mapas de teclas van mucho más allá de una simple reasignación: admiten escribir caracteres UTF, emoji, lanzar macros, ejecutar acciones del sistema y de aplicaciones, ajustar reglas con precisión y definir condiciones de activación
- Tecloid funciona con cualquier teclado, ratón u otro dispositivo con botones
- Incluye funciones avanzadas como un menú de emoji para elegir visualmente emoji y símbolos, y un menú de acciones rápidas para explorar y ejecutar acciones o insertar fragmentos de texto

![Editor visual de capas de Tecloid](/media/feature-editor.webp)

## Por qué Tecloid

Tecloid nació porque su autor no encontraba un mapeador de teclado completo, con una buena interfaz de usuario y que además permitiera crear mapas de teclas multiplataforma.

Y lo más importante: el autor quería una plataforma para hacer realidad las ideas de [Left Hand Control](./lhc) (LHC). LHC replantea por completo cómo usamos la computadora con el teclado: un enfoque nuevo para trabajar con mayor productividad en el equipo.

Dicho esto, LHC no es el único propósito de Tecloid. Ante todo, Tecloid es un mapeador de teclado completo y de propósito general.

## Qué ofrece Tecloid a los usuarios

La reasignación básica de teclas y las capas no son nada nuevo en un mapeador, por supuesto. Lo poco habitual es encontrar todas las capacidades adicionales de Tecloid reunidas en una sola aplicación multiplataforma que funcione lista para usar, sin capas intermedias ni soluciones improvisadas.

Entre las funciones más valoradas se encuentran:

- **Reasignación sencilla de atajos de aplicaciones** — reorganiza los atajos predeterminados incómodos de cualquier aplicación para colocarlos donde te resulten más cómodos. Reasignarlos en Tecloid es más simple que hacerlo dentro de cada aplicación, donde hay que lidiar con conflictos. Muchos usuarios avanzados trasladan los atajos frecuentes al lado izquierdo del teclado para mantener la mano derecha en el ratón
- **Capacidades ocultas del sistema operativo** — Tecloid te anima a aprovechar las excelentes funciones integradas en los sistemas operativos modernos que suelen quedarse sin usar por tener atajos incómodos o inconsistentes: escritorios virtuales, cambiar a una distribución de teclado específica, abrir el historial del portapapeles y más
- **Símbolos en una capa dedicada** — resuelve el viejo problema de los signos de puntuación y símbolos que cambian de lugar entre distribuciones de idioma. Por ejemplo, el QWERTY inglés y el QWERTY español tienen una disposición de letras casi idéntica, pero una distribución de símbolos muy diferente; lo mismo ocurre con el cirílico y otras distribuciones. Es mucho más práctico tener los símbolos frecuentes en una única capa independiente del idioma, como en [LHC](./lhc#layer-symbols)
- **Emoji** — escribe rápidamente los emoji que más usas, algo que suele ser mucho más incómodo en una computadora que en un teléfono
- **Fragmentos de texto** — inserta fragmentos de texto con un par de pulsaciones, algo especialmente útil en la era de la IA (por ejemplo, «Continúa desde donde lo dejaste» o «Aplica todo lo que recomiendas»)
- **Menú unificado de acciones del sistema** — mantén un único menú coherente de acciones del sistema en todos tus equipos, ya sea al cambiar de sistema operativo o al pasar de una computadora de escritorio a una portátil. Ajusta el volumen de los altavoces, el brillo de la pantalla, silencia o activa el sonido y el micrófono, y mucho más con un par de pulsaciones
- **Selector visual de acciones y emoji** — en lugar de memorizar decenas de atajos poco frecuentes o recordar dónde está cada emoji y fragmento en tu teclado, elígelos visualmente desde un menú emergente
- **Solución a Ctrl+C y Ctrl+V en terminales de Linux** — por motivos históricos, `Ctrl+C` cancela el comando en ejecución en las terminales en lugar de copiar texto. Con Tecloid, copiar es copiar y cancelar es cancelar. Tampoco necesitas un atajo distinto como `Ctrl+Shift+V` para pegar en terminales: la misma acción de pegar (`sys:paste`) funciona en todas partes
- **Macros integradas de edición de texto** — una colección seleccionada por Ivan Key que funciona en cualquier editor de texto, navegador y sistema operativo. Copia una línea completa, corta/copia/reemplaza el texto a la izquierda o derecha del cursor, recorta la mitad izquierda o derecha de una palabra, inserta en la línea superior o inferior y mucho más, todo con una sola pulsación. Para muchos flujos de trabajo, esto aporta una gran potencia de edición sin necesidad de aprender un editor complejo como Vim
- **Reglas condicionales** — una función poco común en otros mapeadores. Limita reglas a una distribución de teclado concreta: reemplaza el apóstrofo por el tipográfico `’` en la [distribución inglesa](./lhc-recommendations#english-layout), coloca `¿` y `¡` en teclas más accesibles en la [distribución española](./lhc-recommendations#spanish-layout), o acerca la letra `ё` en la [distribución rusa](./lhc-recommendations#russian-layout)

## Cómo se compara Tecloid con otros mapeadores

Otras soluciones solo cubren una parte del problema: el firmware de teclados programables (**QMK / Vial / ZMK**) no funciona en teclados de portátiles ni en teclados convencionales y no puede escribir de forma nativa símbolos UTF-8 arbitrarios ni emoji; los mapeadores de consola (**Kanata**, **keyd**, **KMonad**, **xremap**) exigen editar manualmente archivos de configuración de texto y presentan problemas al escribir puntuación en escritorios Linux modernos con Wayland; y herramientas como **Input Remapper** o **AutoHotkey** están atadas a un único sistema operativo.

Para más detalles, consulta [Comparación de Tecloid con KMonad, Kanata, keyd, Input Remapper, AutoHotkey y QMK / Vial / ZMK](./comparison).

## Filosofía y objetivo de Tecloid

Tecloid es ante todo un mapeador de teclado universal, aunque al haber surgido a partir de LHC heredó parte de su filosofía: en concreto, priorizar la mano izquierda. Esto se refleja en los menús de emoji y acciones rápidas, donde los elementos se seleccionan con teclas situadas bajo la mano izquierda. Además:

- Tecloid va más allá de la reasignación tradicional y busca poner el **control total de tu computadora**, tus aplicaciones y la edición de texto al alcance de tus dedos
- En ese sentido, Tecloid no es solo un mapeador: es un **centro de mando** para manejar tu equipo desde el teclado
- **Portabilidad y coherencia multiplataforma** — crea tus mapas de teclas una sola vez, cópialos a tus otros equipos y obtén exactamente la misma experiencia en distintos sistemas operativos y dispositivos
- **Potencia sin sacrificar la facilidad de uso** — la flexibilidad y una interfaz limpia rara vez van de la mano; Tecloid aspira a ser la excepción, ofreciéndote una experiencia fluida y la libertad de llevar a cabo cualquier idea

En última instancia, el objetivo principal de Tecloid es abordar un gran problema histórico: los atajos incómodos e inconsistentes entre sistemas operativos y aplicaciones cotidianas.

El autor de Tecloid, Ivan Key, invita a replantear los atajos en los sistemas operativos de escritorio y las aplicaciones para establecer estándares compartidos, y Tecloid hace que eso sea viable. La comunidad puede diseñar mapas de teclas estandarizados para editores de video, DAW, editores gráficos y más, y compartirlos para que cualquiera pueda descargarlos, usarlos en su sistema operativo y cambiar sin fricción entre plataformas y programas.

Y ahí es donde entras tú: crea mapas de teclas, debate ideas en línea, encuentra mejores soluciones y comparte tus mapas de teclas con los demás.

## Seguridad y privacidad {#security}

Como los mapeadores de teclado interceptan y reasignan pulsaciones, algunos antivirus pueden marcarlos por error como registradores de teclas (*keyloggers*). Estos son los principios de seguridad y privacidad que sigue Tecloid:

- [Código abierto](https://github.com/bozonx/tecloid) — cualquier persona (o IA) puede inspeccionar el código
- Sin IA integrada (toda una rareza hoy en día 😉)
- Cero solicitudes de red — Tecloid nunca se conecta a internet
- Sin archivos de registro ni registro de pulsaciones en ningún lugar. En el disco, Tecloid solo accede a su archivo de configuración y a tus archivos de mapas de teclas, nada más
- Sin sistema de complementos — el comportamiento del programa no puede ser modificado por código de terceros

Puedes comprobar todo esto por tu cuenta: clona el repositorio (`git clone https://github.com/bozonx/tecloid.git`) y pídele a tu agente de IA que verifique cada una de las afirmaciones anteriores.
