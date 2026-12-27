---
title: Consejos para crear tus propios mapas de teclas
description: Consejos prácticos y patrones para crear mapas de teclas cómodos y portables en Tecloid.
---
# Consejos para crear tus propios mapas de teclas

Aquí tienes varias recomendaciones para diseñar tus propios mapas de teclas, evitar errores comunes y sacar buenas ideas. Si usas [Left Hand Control](./lhc), también vale la pena revisar los consejos de personalización del [mapa de teclas LHC](./lhc-recommendations).

## Cómo elegir una acción: orden de prioridad {#action-priority}

Cuando una acción puede dispararse de más de una manera, revisa estas opciones en orden:

1. Si lo que buscas está en **Acciones del sistema**, dales prioridad: Tecloid se encarga de que esas acciones sean lo más multiplataforma posible
2. Si no está ahí, busca en **Multimedia e inicio** y **Sistema**. Estas disparan códigos de teclas que normalmente no existen en los teclados físicos pero sí son compatibles con el sistema operativo, y muchos funcionan en varias plataformas
3. Si aún no encuentras lo que necesitas, simula el atajo de teclado que activa esa acción en tu aplicación
4. Si la compatibilidad multiplataforma no te importa, revisa qué hay disponible en **KDE** y **XDG**
5. Si nada de lo anterior encaja, considera lanzar aplicaciones o scripts externos [desacoplándolos mediante F13–F24](#decouple-with-f13)

## ¿Conviene usar Space como disparador de capa?

En internet suele haber guías e incluso utilidades que permiten usar Space como disparador de capa: al mantener pulsado Space se abre una capa donde puedes asignar todo tipo de acciones. La idea suena tentadora porque da la impresión de que Space está infrautilizado haciendo una sola tarea (escribir un espacio) y provoca darle más funciones. Tecloid admite esto de serie sin necesidad de utilidades adicionales.

Sin embargo, usar Space como disparador de capa solo tiene verdadero sentido en mapas de teclas pensados para [aplicaciones específicas](#app-keymaps), como editores 3D, editores gráficos, editores de video, DAW, etc. En esos casos resulta práctico y eficaz.

Para mapas de teclas de propósito general usados para escribir texto, es mejor no usar Space como disparador de capa y dejarle su única función de escribir un espacio. El problema principal es el solapamiento de pulsaciones provocado por cómo se mueven las manos al escribir rápido. Es muy frecuente que otro dedo pulse la siguiente tecla mientras Space sigue presionado; si Space abre una capa, obtendrás una acción de la capa en lugar de la letra que querías escribir.

## Desacoplar scripts mediante F13–F24 {#decouple-with-f13}

Para lanzar scripts de Bash o PowerShell desde Tecloid, lo mejor es desacoplarlos usando códigos de teclas sin usar. Así mantienes tu mapa de teclas multiplataforma y cuentas con una forma limpia y segura de ejecutar scripts personalizados.

En la configuración de tu sistema operativo, registra atajos globales usando teclas como `F13`–`F24` u otros códigos de teclas libres y asígnalos para ejecutar tus scripts. Para evitar posibles conflictos, añade un modificador — por ejemplo, vincula un script a `ControlLeft+F13`.

## Mapas de teclas para aplicaciones de trabajo {#app-keymaps}

Más allá de los mapas de teclas de propósito general (como [Left Hand Control](./lhc)), Tecloid te permite crear mapas de teclas independientes para aplicaciones específicas: editores gráficos, DAW, programas de modelado 3D, editores de video y más.

### ¿Por qué crear mapas de teclas separados por aplicación?

- Una de las razones principales es trasladar las acciones clave de la aplicación a la mitad izquierda del teclado para que tu mano derecha pueda permanecer en el mouse — algo especialmente útil en editores gráficos y 3D
- Mantiene las acciones específicas de cada aplicación fuera de tu mapa de teclas principal de uso general
- Puedes crear mapas de teclas para distintas aplicaciones colocando acciones equivalentes en las mismas teclas; por ejemplo, mantener zoom, cambio de pestañas, buscar y reemplazar, etc., en las mismas posiciones en todas tus herramientas de trabajo
- Un mapa de teclas específico para una aplicación es fácil de llevar [entre computadoras](./keymaps#transfer) y de compartir con otras personas

### Enfoques habituales

- Si usas [LHC](./lhc), puedes hacer una copia de LHC para cada aplicación de trabajo y reemplazar la capa de la tecla App (que normalmente contiene la capa del Ctrl izquierdo) por una capa personalizada con las acciones principales de esa aplicación
- Puedes colocar todas las acciones directamente en la capa base como reglas. Solo ten en cuenta que, si necesitas escribir texto dentro de la aplicación, tendrás que volver antes a tu mapa de teclas principal
- Otra excelente opción es colocar los atajos menos usados en el menú de [acciones rápidas](./quick-actions), para no tener que memorizarlos y poder elegirlos visualmente por nombre desde el menú emergente
- Si solo necesitas unas pocas acciones, puedes [reemplazar algunas teclas de la capa Ctrl estándar](./lhc-recommendations#unused-ctrl-keys) con atajos para tus aplicaciones

## Cómo configurar el cambio a mapas de teclas personalizados

Técnicamente, el cambio por número de mapa de teclas se configura con la acción **Activar mapa de teclas N** — consulta [Cambiar de mapa de teclas desde el teclado](./keymaps#switch-by-key) para ver los detalles. A continuación tienes consejos prácticos para organizar el cambio de forma limpia.

### Prueba este patrón

- Mantén un mapa de teclas de propósito general para texto, navegación web y uso diario, como [Left Hand Control](./lhc)
- Crea un mapa de teclas separado para casos especiales como [aplicaciones individuales](#app-keymaps)
- Evita recorrer tres o más mapas de teclas en bucle; en su lugar, cambia siempre pasando por tu mapa de teclas principal, por ejemplo: LHC `<=>` VideoEditor, LHC `<=>` Blender
- Usa la misma tecla para alternar entre tu mapa de teclas de propósito general y uno especial. Funciona igual que Caps Lock en una distribución estándar: pulsa una vez para pasar al mapa de teclas en mayúsculas y pulsa de nuevo para volver al original. Del mismo modo, una sola tecla alterna entre dos mapas de teclas
- Para poder saltar desde cualquier mapa de teclas a cualquier otro, coloca las teclas de cambio de todos tus mapas de teclas dentro de cada uno de ellos

### Cómo elegir teclas para cambiar

- Las teclas sin usar del rango F1–F12 son excelentes candidatas para cambiar a mapas de teclas personalizados
- F1 es probablemente la mejor opción de todas: seguramente ni recuerdes la última vez que la usaste 😉
- Muchas otras teclas F también se usan poco o nada, salvo en aplicaciones de terminal como Midnight Commander, donde tienen mucho uso
- Si usas LHC, puedes reasignar con total libertad todas las teclas F de tu teclado, ya que LHC te da acceso a ellas en la capa F-keys
- Otras teclas sin usar en LHC también funcionan bien para cambiar de mapa de teclas: `Backquote` (a la izquierda de `1`), `]`, `\`, `-`, `=`, `Backspace` y `Enter`
