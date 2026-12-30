# Truco

Truco Argentino 1 contra 1, a 30 puntos y sin flor, contra una IA. La meta es superar a la aplicación **Truco Blytz**, cuya IA es muy anticuada.

- [En qué estamos](#en-qué-estamos)
- [Cómo jugar](#cómo-jugar)
- [Qué algoritmo usa la IA](#qué-algoritmo-usa-la-ia)
- [Paso a paso: dudas y cómo se resolvieron](#paso-a-paso-dudas-y-cómo-se-resolvieron)
- [Observaciones jugando](#observaciones-jugando)
- [Lo que queda por delante](#lo-que-queda-por-delante)
- [Referencias](#referencias)
- [Proyecto: carpetas, comandos y reglas](#proyecto-carpetas-comandos-y-reglas)

## En qué estamos

*Al 30 de diciembre de 2026.*

**Se puede jugar desde el navegador, en la computadora o en el celular: https://agustinlopez99dev.github.io/truco/**

Estamos en la etapa de probarla jugando y anotar las jugadas que llaman la atención.

| Etapa | Estado |
| --- | --- |
| Elegir el algoritmo y las reglas | Hecho |
| Motor del juego, bots de prueba y comparador | Hecho |
| IA base (estrategia de truco-solver) | Hecho |
| Versión jugable local, con registro de manos | Hecho |
| Medición contra nuestros bots | Hecho |
| Versión web provisoria (GitHub Pages) | Hecho |
| Pruebas jugando | **En curso** |
| Comparación contra Truco Blytz | Pendiente |
| Adaptación al rival, perfiles, web definitiva y flor | Pendiente |

## Cómo jugar

### Desde el navegador

Entrar a https://agustinlopez99dev.github.io/truco/. No hace falta instalar nada.

- La primera vez tarda un poco más, y cada tanteador nuevo baja su parte de la estrategia (menos de 1 MB).
- El juego corre en el equipo de cada uno: en un celular la IA puede tardar más.
- Las manos, las notas y el tanteador quedan **solo en ese navegador**. En "Historial" está el botón "Descargar mis manos" para pasarlas.
- Si se recarga la página, sigue desde el último tanteador y reparte de nuevo la mano que estaba a medias.

### En la computadora

Desde la carpeta del proyecto:

```bash
cargo run --release -p juego
```

Después abrir http://127.0.0.1:8787. Se corta con Ctrl+C. Cada mano terminada queda en `registros/` y se revisa en "Historial".

Necesita la estrategia en `datos/tabla` (1,4 GB), que no está en el repositorio. Se baja de la versión publicada:

```bash
crates/web/bajar-datos.sh
```

### Sonido de prueba (temporal)

Para que probar no sea tan aburrido, la IA dice en voz alta lo que canta y suena una música suave. Se apagan con los botones "Voz" y "Música", y empiezan a sonar después del primer clic.

Es provisorio. Para sacarlo:

1. Borrar `crates/juego/src/sonido.js`.
2. Borrar las dos líneas marcadas "sonido temporal" en `crates/juego/src/pagina.html`.
3. Borrar `SONIDO` y la ruta `/sonido.js` en `crates/juego/src/main.rs`, y `sonido.js` en `crates/web/armar.sh`.
4. Borrar esta sección.

## Qué algoritmo usa la IA

Conviene separar dos cosas, porque lo que elegimos al principio no es exactamente lo que juega hoy.

| | Lo que elegimos al inicio | Lo que juega hoy |
| --- | --- | --- |
| Algoritmo | MCCFR (CFR con muestreo) | Predictive CFR+ (sin muestreo) |
| Quién calcula la estrategia | Nosotros, en la Mac | Ya calculada por [truco-solver](https://github.com/ivoelbert/truco-solver) |
| Qué busca | Sumar puntos en cada mano | Ganar el partido según el tanteador |
| Cartas | Agrupadas en 5 o 7 grupos | Fuerza y tantos; cartas exactas al final de la mano |

Las dos son de la familia **CFR** (minimización del arrepentimiento contrafactual): el programa juega contra sí mismo, anota cuánto "se arrepiente" de no haber elegido cada opción y, con el tiempo, su estrategia promedio se acerca a un equilibrio. Contra un equilibrio nadie puede sacar ventaja en promedio: miente y varía solo, pero tampoco castiga a propósito los errores de un rival.

**Cómo decide durante una mano:**

1. Hasta que se define el envido, consulta lo calculado de antemano para ese tanteador.
2. Después resuelve en el momento el resto de la primera baza, y exactamente la segunda y la tercera, teniendo en cuenta qué manos puede tener el rival según lo que hizo.
3. Obtiene una probabilidad para cada jugada y sortea una. Nuestro juego le pone un tope de unos 6 segundos; si se pasa, usa el cálculo preliminar.

**Por qué usamos esta base:**

- Ya estaba calculada para los 900 tanteadores y nos ahorró el entrenamiento.
- Considera el tanteador, algo que nuestra primera tabla no iba a hacer.
- Devuelve probabilidades, así que encima se pueden poner perfiles y adaptación.
- Licencia MIT: permite usarla, también comercialmente, conservando el aviso de autoría.

**Qué hay que tener presente:**

- Es un proyecto muy nuevo, de una sola persona. Su autor informa que casi no se puede explotar (0,004 a 0,012 puntos por mano); no lo verificamos por nuestra cuenta.
- Nunca se va al mazo. Según el autor, con estas reglas nunca conviene más que seguir jugando.
- No contempla flor.

## Paso a paso: dudas y cómo se resolvieron

### 1. ¿Qué algoritmo usar?

**Duda:** entre MCTS, CFR y MCCFR, cuál conviene para Truco.

| Opción | A favor | En contra |
| --- | --- | --- |
| MCTS (búsqueda en árbol de Monte Carlo) | Fácil, sin entrenamiento previo | Pensado para juegos sin información oculta: miente mal y puede ser predecible |
| CFR | Difícil de explotar; miente solo | Cada iteración recorre todo el árbol, muy caro |
| MCCFR | Lo bueno de CFR con iteraciones baratas | Más ruido; necesita agrupar situaciones |

**Resolución:** MCCFR, entrenado jugando contra sí mismo. Una aclaración que salió acá: MCCFR no es una mezcla de MCTS y CFR, sino CFR que recorre solo una muestra del árbol.

### 2. ¿Con qué reglas?

**Resolución:** 1 contra 1, a 30 puntos, sin flor. Los detalles se fueron cerrando así:

| Duda | Decisión |
| --- | --- |
| ¿Se puede ir al mazo con un canto sin responder? | Sí. Equivale a no quererlo y abandonar la mano. |
| ¿Qué cantos se pueden hacer en cada momento? (no hay retruco sin truco) | Se dibujaron las máquinas de estados del truco y del envido, con los puntos de cada cadena. |
| Si el mano ya jugó su carta y el pie canta truco, ¿puede decir "el envido va primero"? | No: al jugar la carta perdió el envido. |
| ¿Cuánto suma el rival si el mano se va al mazo sin cantos? | 2: uno por el truco y uno por el envido que no se cantó. Al principio habíamos puesto 1. |

### 3. ¿Con qué lenguaje y en qué equipo?

**Duda:** cómo hacerlo sin dejar la computadora 7 u 8 horas, y si la máquina alcanzaba.

**Resolución:** Rust, en una MacBook Pro M4 (10 núcleos, 16 GB), con un SSD externo de 1 TB para datos pesados. Se escribió un [plan de nueve pasos](https://claude.ai/artifact/WEU4KN8QzEXkCY8A5Dj3M8) y un [resumen para quien no programa](https://claude.ai/artifact/9R4UrHV85ZvdfHWAAYfNBG). La placa de video no sirve para este tipo de tabla.

### 4. ¿Cómo saber que las reglas y el método están bien?

**Duda:** comprobarlo antes de gastar horas de cálculo.

**Resolución:**

- Motor de reglas con pruebas, más un millón de manos al azar sin errores.
- Cuatro bots sin inteligencia como vara de medir: **Azar** (cualquier jugada), **Paga todo** (quiere todo, nunca canta), **Canta todo** (canta siempre que puede) y **Reglas** (como un principiante prolijo).
- MCCFR probado en Kuhn poker, un juego mínimo con solución conocida: llegó a ella (−1/18).

**Lo que aprendimos:** el bot de Reglas es flojo contra un rival agresivo (apenas 58% contra Canta todo), así que ganarle no alcanza como prueba.

### 5. ¿Entra la tabla en la computadora?

**Duda:** la estimación inicial decía que sí (4 GB). Al medir, la tabla llegaba a 20 millones de situaciones en 5 segundos y seguía creciendo.

**Resolución:** la estimación estaba muy mal. Con todas las cartas y toda la historia eran unos 120.000 millones de situaciones. La salida era **agrupar** cartas parecidas y recordar menos: 45 millones (5 grupos, 3,6 GB) o 128 millones (7 grupos, unos 6 GB). Se perdía finura; por ejemplo, con 5 grupos la IA no distinguía el ancho de espada del 7 de oro.

### 6. ¿Esto es un modelo de IA? ¿Se van a poder hacer personajes?

**Resolución:** sí, es un modelo que aprende jugando contra sí mismo, sin redes neuronales. No hace falta entrenar uno por personaje: la base devuelve probabilidades y cada perfil las ajusta antes de elegir.

### 7. ¿Ya existe algo mejor hecho?

**Duda:** antes de entrenar, ver si alguien ya había publicado una tabla mejor.

**Resolución:** sí. truco-solver publica la estrategia calculada para todos los tanteadores. La primera búsqueda no lo había encontrado. Se decidió no entrenar y probarlo contra nuestras reglas y bots. También se miraron otros proyectos (ver [Referencias](#referencias)), con menos evidencia o sin licencia para reutilizarlos.

### 8. ¿Qué problemas aparecieron al adoptarlo?

| Problema | Solución |
| --- | --- |
| Su librería de cálculo pedía una versión más nueva de Rust | Se adaptó nuestra copia sin actualizar nada en la Mac; sus pruebas siguen pasando. Ver `terceros/truco-solver/CAMBIOS-LOCALES.md`. |
| Error nuestro: si el envido llevaba a alguien a 30, la mano seguía jugándose | Corregido en el motor: la mano se corta ahí. |
| Algunas jugadas tardaban demasiado | Se conserva lo calculado durante la mano y hay un tope de tiempo. |

### 9. ¿Cómo jugarlo?

- **Resolución:** una página local contra la IA.
- **Duda:** las cartas dibujadas mareaban. Se cambiaron por la baraja española clásica.
- **Duda:** las jugadas raras se anotaban a mano. Se agregó el registro de manos con notas.

### 10. ¿Cuán buena es?

40 partidos contra cada bot, con el margen de error del 95%:

| Contra | Partidos que gana la IA |
| --- | --- |
| Azar | 92,5% (±8) |
| Paga todo | 95% (±7) |
| Canta todo | 70% (±15) |
| Reglas | 77,5% (±13) |

En 8.162 decisiones no hubo errores ni situaciones sin respuesta. Cada jugada tardó 1,8 segundos en promedio y la peor 29, con la máquina ocupada.

**Qué no dice:** cuán fuerte es contra personas o contra Truco Blytz, y con 40 partidos el margen es grande. No aplasta a los bots flojos porque juega para que no la puedan aprovechar, no para aprovecharse de cada rival.

## Observaciones jugando

Primera impresión: **juega bastante bien**. Estas jugadas llamaron la atención, sin que necesariamente estén mal.

| Lo que se vio | Qué encontramos |
| --- | --- |
| Aceptó un vale cuatro con un 4 | Sin la mano completa no se puede saber. Puede ser correcto si le alcanzaba con empardar, o si con el "no quiero" ya perdía el partido. |
| Canta mucho falta envido; en la vida real no se arriesga tanto | Con el tanteador parejo casi nunca abre con falta. Yendo atrás sí: siendo mano, en el 92% de las manos con 5 a 20 y en el 96% con 10 a 25. |
| Cantó falta con 7 de envido yendo 18 a 24: parece que "se rinde" | La falta valía 6. Según el cálculo del solver es lo que más chance de ganar le da frente a un rival perfecto, y si no se la quieren suma 1. Para una persona se siente como rendirse: a corregir con una capa superior. |
| Al comienzo parecía mentir mucho y después se equilibró | No aprende ni cambia durante el partido. Con 7 tantos o menos canta envido 1 de cada 4 veces como mano y 1 de cada 3 como pie. Pudo ser el azar, o que iba atrás. |
| "Fue a la pesca muy agresivo, pero no estaría mal" | Tenía 32 de envido, subió a real envido (lo hacía el 76% de las veces) y ganó 5 puntos. |

## Lo que queda por delante

El orden es una propuesta y se puede cambiar.

### 1. Seguir jugando y anotando

Juntar manos en el registro. Sirve para decidir qué corregir y para probar la adaptación.

### 2. Comparar contra Truco Blytz

Es la meta del proyecto y se hace a mano. Con 50 partidas el margen ronda los ±14 puntos, así que sirve como orientación.

### 3. Que la IA se adapte al rival

Era una de las bases del planteo inicial. Hoy la IA juega igual contra cualquiera.

- **Idea:** llevar la cuenta de cómo juega cada rival (cuánto miente en el envido y el truco, cuánto quiere, cuánto se achica) e inclinar las probabilidades de la IA en consecuencia.
- **Solo con lo que una persona vería:** el registro guarda las cartas de los dos, pero la adaptación no puede usar las que no se mostraron.
- **De a poco:** con pocas manos pesa casi nada y gana peso a medida que hay datos.
- **Riesgo:** al apartarse del equilibrio, un rival atento puede engañarla. Hay que ponerle un límite.
- **Cómo saber si funciona:** debe ganar más que hoy contra Canta todo y Paga todo, sin perder contra los demás.

### 4. Jugar más como una persona

Moderar la falta envido y las mentiras. Baja un poco la fuerza teórica, así que hay que medirlo.

### 5. Perfiles de jugador

Una capa sobre las probabilidades, sin entrenar un modelo por personaje. Ejemplo con números inventados:

| Personaje | Canta truco con cartas flojas | Canta truco con cartas muy buenas |
| --- | --- | --- |
| Base | 20% | 60% |
| Mentiroso | 45% | 60% |
| Pescador | 10% | 20% (espera que cantes) |
| Agresivo | 40% | 85% |

Se pueden mezclar. Cuidados: un personaje marcado juega peor (sirve como nivel de dificultad) y, si la base nunca hace algo, el perfil necesita un mínimo propio.

### 6. Versión web

Hoy hay una **provisoria** en GitHub Pages, donde todo corre en el navegador de cada uno. Para la definitiva, lo que mejor encaja es que **calcule un servidor**:

- la IA juega igual en cualquier celular;
- todas las manos quedan juntas, que es lo que necesita la adaptación al rival;
- las cartas de la IA no salen del servidor (hoy alguien con conocimientos podría verlas);
- a cambio hay que pagarlo, y el costo sube si juegan muchos a la vez.

Faltan la interfaz definitiva, una partida por persona y el acceso.

### 7. Flor

No está en el motor ni en la estrategia. A cada jugador le toca en 1 de cada 20 manos. Hay dos caminos:

- **Reglas simples para la flor:** rápido, pero juega peor en esas manos.
- **Recalcular toda la estrategia con flor:** más preciso, pero son días de cálculo y cambios en el solver.

### Pendientes menores

- La IA no se va al mazo.

## Referencias

| Referencia | Para qué la usamos |
| --- | --- |
| [ivoelbert/truco-solver](https://github.com/ivoelbert/truco-solver) ([página](https://ivoelbert.github.io/truco-solver/)) | La estrategia que juega hoy (MIT) |
| [Brown y Sandholm](https://arxiv.org/html/1809.04040v3) | Cómo dar menos peso a las primeras iteraciones en MCCFR |
| [tomzvilla/truco-cfr](https://github.com/tomzvilla/truco-cfr) | Antecedente con redes neuronales (63% contra sus propias reglas) |
| [marcosreyuttone/truco](https://github.com/marcosreyuttone/truco) | Antecedente que resuelve solo el envido; sin licencia |
| [fede-h/truco-bot](https://github.com/fede-h/truco-bot/issues/6) | Advertencia: versiones de CFR que se estancaron y perdían contra reglas simples |
| [Baraja española de Basquetteur](https://commons.wikimedia.org/wiki/File:Baraja_espa%C3%B1ola_completa.png) | Las cartas del juego (CC BY-SA 3.0) |

## Proyecto: carpetas, comandos y reglas

### Carpetas

- `crates/motor`: reglas, turnos y puntaje.
- `crates/arena`: bots de prueba y comparador.
- `crates/cerebro`: conecta el motor con truco-solver y devuelve la probabilidad de cada jugada.
- `crates/juego`: servidor local y página para jugar contra la IA.
- `crates/web`: la misma partida y la misma IA compiladas para el navegador.
- `crates/solver`: nuestro MCCFR de la primera etapa, validado con Kuhn poker. Hoy no interviene en el juego.
- `terceros/truco-solver`: copia del solver, con su licencia.
- `registros/`: historial de manos y notas.
- `datos/tabla`: la estrategia descargada de truco-solver (1,4 GB).

### Comandos

Publicar la versión web (arma `dist/` y la sube a la rama `gh-pages`; necesita la estrategia, `gh` con sesión iniciada y `rustup target add wasm32-unknown-unknown`):

```bash
crates/web/publicar.sh
```

Pruebas:

```bash
cargo test --release
```

Bots de prueba entre ellos:

```bash
cargo run --release -p arena --bin arena
```

IA contra los bots (carpeta, pares de partidos, esfuerzo, límite en segundos):

```bash
cargo run --release -p arena --bin solucion -- datos/tabla 20 1 6
```

Cada cuánto canta la IA, según tantos y tanteador:

```bash
cargo run --release -p arena --bin frecuencias -- datos/tabla
```

### Reglas del motor

La estrategia de la IA se calculó con estas reglas; cambiar alguna obliga a revisarla.

- Falta envido: suma lo que le falta al puntero para llegar a 30.
- Empate de tantos: gana el mano. El pie solo dice sus tantos si gana.
- El envido se canta en la primera baza, antes de jugar la carta propia. Querer un truco lo cierra.
- Pardas: primera parda, define la siguiente. Segunda o tercera parda, gana quien ganó la primera. Tres pardas, gana el mano.
- Después de una parda sale el mano.
- Irse al mazo: el rival suma el truco en juego. Si el mano se va antes de jugar y sin ningún canto, suma 2. Se puede decir con un canto sin responder y equivale a no quererlo; si el canto es de envido, el rival suma además el envido no querido. Con el envido ya querido, esos tantos no se pierden.
- En un partido, el envido se anota antes que el truco. Si el envido lleva a alguien a 30, la mano se corta ahí.
