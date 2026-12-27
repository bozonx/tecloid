---
title: Primeros pasos
description: Selecciona tus dispositivos, prueba Left Hand Control y crea tu propio mapa de teclas en Tecloid.
---
# Primeros pasos

Si es tu primera vez con un mapeador de teclado, echa un vistazo al [Glosario](./glossary) y al resumen de la [Interfaz de la aplicación](./interface).

Después de [instalar Tecloid](./installation), selecciona los dispositivos que quieres que gestione el mapeador y crea un mapa de teclas; con eso ya estarás listo para empezar.

## Selecciona tu teclado y ratón

1. Abre **Configuración → Mapeador**
2. En **Dispositivos**, haz clic en [Elegir dispositivos…]
3. En la ventana que se abre, selecciona los teclados, ratones y otros dispositivos con botones que quieras que Tecloid gestione

Si encuentras algún problema, consulta [Solución de problemas](./troubleshooting).

## Crea un mapa de teclas

Una buena forma de empezar es con el mapa de teclas [Left Hand Control](./lhc) (LHC): ve a la página **Mapas de teclas** y haz clic en [+ Left Hand Control].

En el modo normal, el primer mapa de teclas de tu biblioteca se marca automáticamente como **Activo**. Si ya tienes otros mapas de teclas, activa LHC desde su tarjeta. Haz clic en [Iniciar] en la barra superior si el mapeador está detenido. [Cómo activar y probar un mapa de teclas](./keymaps#activate)

Si ya tienes un archivo `.tecloid-keymap` (o texto JSON), puedes cargarlo de inmediato con [Importar] en la página **Mapas de teclas** (consulta [Transferencia de mapas de teclas y copias de seguridad](./keymaps#transfer)).

## Crea un mapa de teclas en blanco y agrega tus propias reglas

1. En la página **Mapas de teclas**, haz clic en [En blanco], escribe un nombre y haz clic en [Crear]. [Cómo crear y abrir un mapa de teclas](./keymaps#create)
2. En la pestaña **Reglas**, haz clic en [Agregar regla]. Elige un [disparador](./rules#trigger), como `F8`, y una [acción](./rules#actions), como `Escape` para una pulsación corta
3. Haz clic en [Guardar] o pulsa `Ctrl+S`. [Cómo guardar cambios](./keymaps#save)
4. Asegúrate de que el nuevo mapa de teclas esté marcado como **Activo**. Si hay otro mapa de teclas activo, haz clic en [Activar] en la tarjeta del nuevo
5. Si el mapeador está detenido, haz clic en [Iniciar]. Pulsa `F8` en el teclado seleccionado y comprueba que Tecloid envía `Escape`. [Cómo probar una asignación](./keymaps#activate)

## Ajustes recomendados tras el primer inicio

- En la pestaña **Principal** de Configuración, elige tu idioma y tema
- En la pestaña **Principal** también puedes activar el inicio de Tecloid al iniciar sesión, y en la pestaña **Mapeador** activar **Iniciar el mapeador al abrir la aplicación**. Así tu mapa de teclas estará listo nada más iniciar sesión (consulta [Bandeja del sistema y funcionamiento en segundo plano](./interface#tray))
- En la pestaña **Mapeador**, ajusta el modo de inserción de texto si el modo automático da problemas. Elige el atajo que se simulará para pegar texto (por ejemplo, `Ctrl+V`) y, si lo deseas, configura un atajo distinto para las terminales
