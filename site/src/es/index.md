---
title: Tecloid — Mapeador gráfico de teclado para Linux y Windows
titleTemplate: false
layout: landing
description: Mapeador de teclado con capas, macros, menús emergentes de acciones y emojis, una interfaz de usuario intuitiva y mapas de teclas multiplataforma.

blocks:
  - type: hero
    id: top
    variant: split
    padding: lg
    glow: true
    eyebrow: Mapeador de teclado · Linux y Windows
    title: 'Tecloid — un <span class="ln-accent">panel de control</span> para tu computadora desde el teclado'
    text: Reasigna teclas de teclados, botones del mouse y otros dispositivos; diseña capas con atajos ergonómicos para el sistema operativo y tus aplicaciones; escribe símbolos UTF-8 sin importar la distribución de teclado activa; inserta emojis y snippets; y crea potentes mapas de teclas multiplataforma desde una interfaz cómoda e intuitiva.
    note: GPL-3.0 · KDE, GNOME, Cinnamon, Windows · Escrito en Rust y Slint.
    image:
      src: /media/mascot.webp
      alt: Mascota de Tecloid — una mano de teclado con teclas y trackballs
      fit: contain
      width: 563
      height: 642
    actions:
      - text: Descargar
        link: '#install'
        variant: brand
        icon: fa6-solid:download
      - text: Documentación
        link: /es/doc
        variant: alt
      - text: GitHub
        link: https://github.com/bozonx/tecloid
        variant: ghost
        icon: fa6-brands:github

  - type: features
    id: features
    bg: soft
    align: center
    eyebrow: Capacidades
    title: Más que un simple mapeador
    text: Herramientas potentes para trabajar más rápido en la computadora, con amplio margen para experimentar
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Capas y disparadores
        text: Manejo de pulsación simple y doble, apertura de capas al mantener pulsada una tecla o combinación, cualquier atajo de teclado como disparador y ajuste fino de cada regla
      - icon: fa6-solid:language
        title: Inserta cualquier símbolo, emoji o texto
        text: Cualquier símbolo —incluso los que no están en tu teclado—, caracteres UTF-8, emojis y snippets de texto pueden escribirse pulsando una tecla o atajo asignado, o bien desde un menú emergente donde los eliges visualmente
      - icon: fa6-solid:sliders
        title: Reglas independientes para cada idioma
        text: Limita reglas para que solo se activen cuando esté seleccionada una distribución de idioma específica. Por ejemplo, reemplaza el apóstrofo recto en inglés QWERTY por el `’` tipográfico recomendado, o asigna `¿` y `¡` cómodamente al escribir en español
      - icon: fa6-solid:desktop
        title: Acciones del sistema multiplataforma
        text: "Muchas funciones del sistema están unificadas en acciones multiplataforma: cambiar escritorios virtuales, ajustar el volumen o el brillo de la pantalla y más. No hace falta mantener un mapa distinto por sistema operativo. Además, resuelve el clásico problema de copiar y pegar en las terminales de Linux"
      - icon: fa6-solid:pen-nib
        title: Macros potentes
        text: Las macros integradas de edición de texto convierten hasta el editor más sencillo —o cualquier campo de texto del navegador— en un editor de texto avanzado.
      - icon: fa6-solid:keyboard
        title: Cualquier teclado y botones del mouse
        text: Tecloid funciona con teclados integrados de portátiles, teclados tradicionales y divididos (split), macropads y botones adicionales del mouse

  - type: feature-split
    id: spotlight
    align: center
    eyebrow: En detalle
    title: Tres ideas que distinguen a Tecloid
    text: Tecloid replantea para qué sirve un mapeador de teclado, con funciones adicionales que llevan el trabajo frente a la computadora a otro nivel.
    mediaRatio: '16/10'
    items:
      - badge: Interfaz nativa
        title: Un editor visual en lugar de editar archivos de configuración a mano
        text: El equilibrio ideal entre potencia de configuración y comodidad de uso. Gestiona tu biblioteca de mapas de teclas, reglas, capas y menús de emojis y acciones rápidas desde un editor visual limpio.
        bullets:
          - Los cambios se aplican al instante
          - Espacio ilimitado para experimentar
          - Mapas de teclas multiplataforma que funcionan igual en Linux y Windows
          - Mapas de teclas estandarizados que puedes compartir en línea e importar de otros usuarios
        image:
          src: /media/feature-editor.webp
          alt: Editor visual de capas de Tecloid mostrando la capa Symbols del mapa Left Hand Control
          fit: contain
        actions:
          - text: Resumen de la interfaz
            link: /es/doc/interface
            variant: alt
          - text: Crear tus propios mapas de teclas
            link: /es/doc/custom-keymap
            variant: ghost
      - badge: Menús en pantalla 5×3
        title: Selección visual rápida de emojis, símbolos UTF, snippets y acciones del sistema
        text: "Los paneles emergentes se abren mediante un atajo sobre cualquier aplicación: elige una acción del sistema o inserta un emoji, un símbolo o cualquier texto. La inserción ocurre justo donde está el cursor de texto en la ventana de tu aplicación."
        bullets:
          - Inserta tus emojis favoritos
          - "Cualquier símbolo UTF: matemáticos, científicos, financieros y tipográficos"
          - "Inserta snippets en dos pulsaciones: frases frecuentes, plantillas de respuesta a clientes, prompts para agentes de IA"
          - "Un único menú consistente de comandos del sistema en distintos sistemas operativos: volumen, brillo, micrófono, historial del portapapeles y todo lo que quieras asignarle"
        image:
          video: /media/feature-popups.mp4
          poster: /media/feature-popups-poster.webp
          alt: Menús emergentes 5×3 de Tecloid en pantalla para elegir emojis y acciones del sistema
          autoplay: true
          fit: cover
        actions:
          - text: Emojis y frases
            link: /es/doc/emoji
            variant: alt
          - text: Acciones rápidas
            link: /es/doc/quick-actions
            variant: alt
      - badge: Método ergonómico incluido
        title: "Left Hand Control: control de la computadora y edición de texto con la mano izquierda"
        text: El mapa de teclas integrado Left Hand Control (LHC) de Ivan Key convierte tu teclado en un panel de control para la computadora y transforma incluso el editor de texto más básico en uno profesional. Es un replanteamiento completo de cómo trabajas con la computadora y el texto, repleto de mejoras que aumentan la productividad y la comodidad, reducen la fatiga y te ayudan a mantener el flujo de trabajo.
        bullets:
          - Tu mano izquierda controla la computadora y edita texto, mientras la mano derecha permanece en el mouse y solo va al teclado para escribir
          - Capas de símbolos unificadas, independientes de la distribución de idioma
          - Totalmente compatible con mecanografía al tacto con diez dedos, así como con las distribuciones Dvorak y Colemak
          - Flujo de trabajo ágil con 4 escritorios virtuales
          - Funciona incluso en teclados minimalistas de 42 teclas
          - "Curva de aprendizaje progresiva: conserva tus hábitos actuales y adopta nuevas funciones paso a paso"
        image:
          src: /media/feature-lhc.webp
          alt: Comparación entre el flujo estándar con desplazamiento constante de la mano derecha entre mouse y teclado frente a Left Hand Control con zona de control en la mano izquierda y la mano derecha en el mouse
          fit: contain
        actions:
          - text: Más información
            link: /es/doc/lhc
            variant: brand
          - text: Plan de aprendizaje progresivo
            link: /es/doc/lhc-recommendations#learning-plan
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Comparación
    title: En qué se diferencia Tecloid de otras soluciones
    text: Todas las herramientas en una sola aplicación, sin depender de hardware programable y sin soluciones improvisadas para escribir texto.
    stickyHead: false
    rowsLabel: Capacidad
    note: La comparación refleja las capacidades integradas de serie, sin scripts ni complementos de terceros. Consulta la [comparación detallada](/es/doc/comparison).
    columns:
      - title: Tecloid
        text: Mapeador de escritorio con GUI
        featured: true
      - title: Vial / QMK
        text: Firmware de teclado
      - title: KMonad / Kanata
        text: Mapeadores de consola
    rows:
      - group: Capacidades principales
        label: Capas, tap-hold, dobles pulsaciones y macros
        values: [true, true, true]
      - group: Hardware
        label: Teclados integrados de portátiles y cualquier teclado estándar
        values: [true, false, true]
      - group: Hardware
        label: Botones del mouse
        values: [true, false, Parcial]
      - group: Hardware
        label: Programación en el firmware del teclado
        values: [false, true, false]
      - group: Usabilidad y funciones
        label: Editor gráfico nativo para reglas y capas
        values: [true, true, false]
      - group: Usabilidad y funciones
        label: Escritura de símbolos UTF-8 arbitrarios, emojis y snippets
        values: [true, Limitado, Con herramientas externas]
      - group: Usabilidad y funciones
        label: Menús emergentes en pantalla para emojis y acciones rápidas
        values: [true, false, false]
      - group: Usabilidad y funciones
        label: Condiciones de reglas según la distribución de idioma
        values: [true, false, Con herramientas externas]
      - group: Usabilidad y funciones
        label: Acciones del sistema multiplataforma (ventanas, escritorios, volumen)
        values: [true, Limitado, Con herramientas externas]
      - group: Plataformas
        label: Puntuación y símbolos independientes de la distribución
        values: [true, false, Con limitaciones]
      - group: Plataformas
        label: Formato de mapa de teclas compartido entre Linux y Windows
        values: [true, true, Parcial]
      - group: Plataformas
        label: Soporte para macOS
        values: [Planificado, true, true]

  - type: features
    id: security
    variant: bordered
    cols: 3
    align: start
    eyebrow: Seguridad
    title: Privacidad por arquitectura
    text: Como un mapeador de teclado trabaja con entrada de bajo nivel, la transparencia, la privacidad y el mínimo privilegio son reglas de ingeniería estrictas en Tecloid.
    items:
      - icon: fa6-solid:code
        title: Código abierto
        text: Código abierto bajo licencia GPL-3.0. Cualquiera puede inspeccionar el código, y también puedes realizar una auditoría de seguridad con tu agente de IA
      - icon: fa6-solid:shield-halved
        title: Arquitectura de seguridad
        text: La aplicación no realiza solicitudes a internet, no recopila telemetría y no registra pulsaciones de teclas. No existen complementos, por lo que su comportamiento no puede alterarse en secreto
      - icon: fa6-solid:file-shield
        title: Mapas de teclas seguros
        text: "Puedes descargar mapas de teclas de otros usuarios con tranquilidad: no contienen llamadas a comandos de shell"

  - type: code
    id: install
    bg: soft
    variant: stacked
    align: center
    width: default
    chrome: false
    eyebrow: Instalación
    title: Listo para usar justo después de instalar
    text: Los paquetes .deb, .rpm y .pkg.tar.zst para Linux configuran automáticamente las reglas de acceso a dispositivos de entrada, sin reinicios ni configuración adicional. Para Windows hay una versión portátil que no requiere instalación.
    items:
      - label: Debian / Ubuntu
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Debian 13+, Ubuntu 24.04+, Kubuntu 25.04+, Linux Mint (Cinnamon X11), KDE neon, TUXEDO OS.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Configura automáticamente el acceso a /dev/uinput para la sesión local actual.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
        caption: Compatible con openSUSE Tumbleweed y Leap 16 (KDE Plasma 6 y GNOME).
      - label: Arch
        lang: bash
        code: sudo pacman -U ./tecloid-*.pkg.tar.zst
        caption: Arch Linux, EndeavourOS, CachyOS, Manjaro. Configura automáticamente el acceso a /dev/uinput para la sesión local actual.
      - label: .tar.gz
        lang: bash
        code: |
          Extrae el archivo y ejecuta
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: "Para Bazzite, sistemas atómicos y otras distribuciones: instala el binario en ~/.local sin sudo; el comando permissions agrega la regla udev una sola vez."
      - label: Windows
        lang: text
        code: Extrae el archivo ZIP de GitHub Releases y ejecuta tecloid.exe
        caption: Versión portátil para Windows 11 x64 (usa Microsoft Visual C++ Redistributable v14 del sistema).
    actions:
      - text: Descargar desde GitHub Releases
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
        icon: fa6-brands:github
      - text: Guía de instalación
        link: /es/doc/installation
        variant: alt

  - type: faq
    id: faq
    align: center
    eyebrow: Preguntas frecuentes
    title: Respuestas a las preguntas clave
    exclusive: true
    items:
      - question: ¿Tengo que aprender el mapa de teclas Left Hand Control para usar Tecloid?
        answer: En absoluto. Tecloid es un mapeador de teclado de propósito general. Puedes crear tu propio mapa de teclas o descargar cualquier otro de internet.
        open: true
      - question: ¿Por qué los antivirus pueden marcar los mapeadores como inseguros?
        answer: "Cualquier mapeador de teclado intercepta eventos del teclado, por lo que los antivirus y SmartScreen tratan estas utilidades con más rigor de lo habitual. La seguridad está respaldada por los principios de Tecloid: el código fuente es completamente abierto bajo GPL-3.0, la aplicación no hace solicitudes a internet, no guarda pulsaciones en disco ni carga complementos de terceros."
      - question: ¿Qué entornos de escritorio de Linux son compatibles?
        answer: Están probados y soportados oficialmente **KDE Plasma 6 en Wayland** (entrada directa de UTF-8 vía EIS a partir de KWin 6.8), **GNOME 46+ en Wayland** (con la extensión incluida de Tecloid) y **Cinnamon en X11** (Linux Mint). En muchas otras distribuciones aún no soportadas oficialmente, la mayoría de las funciones igualmente funcionan; los inconvenientes suelen limitarse a la inserción de texto y algunas funciones secundarias. Consulta la [matriz de sistemas operativos y entornos de escritorio](/es/doc/os-support) para más detalles.
      - question: ¿En qué se diferencia la versión para Windows 11?
        answer: "Todas las funciones están disponibles en Windows 11, pero debido a limitaciones del propio Windows no es posible seleccionar dispositivos individuales para reasignar: se seleccionan todos a la vez. Además, el mapeador no actúa en ventanas ejecutadas con privilegios de administrador a menos que se inicie como administrador."
      - question: ¿Hay soporte para macOS?
        answer: macOS todavía no es compatible, aunque el soporte está planificado para el futuro.
    actions:
      - text: Inicio rápido tras la instalación
        link: /es/doc/getting-started
        variant: alt
      - text: Solución de problemas
        link: /es/doc/troubleshooting
        variant: ghost

  - type: cta
    variant: card
    bg: brand
    surface: soft
    id: cta
    title: Lleva tu productividad y comodidad en la computadora al siguiente nivel
    text: Descarga ahora y empieza a mejorar tu productividad de inmediato
    note: Gratuito y de código abierto · GPL-3.0-or-later
    actions:
      - text: Descargar gratis
        link: https://github.com/bozonx/tecloid/releases
      - text: Abrir documentación
        link: /es/doc
        variant: alt
---
