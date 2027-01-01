# CompiladorLN

Compilador didáctico en Rust con una interfaz HTML/CSS/JS para editar datos e instrucciones. La fuente definida por la especificación es lenguaje de máquina por localidades; no hay una sintaxis adicional de pseudolenguaje de alto nivel.

## Ejecución

### macOS / Linux

```bash
cargo run
```

Abre `http://localhost:8080`. Para cambiar el puerto:

```bash
PORT=3000 cargo run
```

### Windows (PowerShell)

```powershell
$env:PORT="8080"
cargo run
```

Abre `http://localhost:8080`.

## Ejemplo original

La interfaz precarga el programa y sus comentarios. Al pulsar **Traducir y ejecutar**, Rust serializa las filas del editor a la fuente mostrada en la vista previa, analiza esa fuente y ejecuta el mismo pipeline. Con entradas `3,4,-6,8` (n=3 y vector `[4,-6,8]`) imprime `6`, con o sin optimización.

```text
000 0 ; constante cero
001 0 ; i
002 0 ; n
003 0 ; suma
004 0 ; promedio
005 0 ; temporal
006 0 ; base A
100 -9 999 999 999 ; delimitador
101 + 0 000 000 001
102 + 0 000 000 002
103 + 0 000 000 003
104 + 0 000 000 004
105 + 0 000 000 005
106 + 0 000 000 006
107 + 8 000 000 002
108 + 8 000 000 005
109 + 5 005 000 111
110 - 1 000 005 005
111 + 6 006 001 005
112 + 7 001 002 108
113 + 0 000 000 001
114 - 6 006 001 005
115 + 1 003 005 003
116 + 7 001 002 114
117 - 2 003 002 004
118 - 8 004 000 000
119 + 9 000 000 000
```

## Formato de fuente

- Datos en `000`–`099`: localidad de tres dígitos, valor entero opcional (si se omite, vale cero) y comentario opcional después de `;`.
- Localidad `000` es constante cero y no admite escritura.
- Separador exacto: `100 -9 999 999 999`.
- Instrucciones desde `101`: localidad, signo, código de operación y tres operandos de tres dígitos. Los espacios entre campos pueden omitirse; por ejemplo, `101 + 8 000 000 001` y `101+8000000001` son equivalentes.
- Se exige un separador y al menos una instrucción FIN `+9`. Se admiten comentarios `;`, `#` y `//`.

El ISA incluye `+0` MOVE; `+1/-1` suma/resta; `+2/-2` multiplicación/división entera; `+3/-3` cuadrado/raíz entera; `+4/-4` salto por igualdad/desigualdad; `+5/-5` salto por `>=`/`<=`; `+6/-6` escritura/lectura de `A[i]`; `+7` incremento y salto cuando `i<n`; `+8` lectura de entrada; `-8` impresión; `+9` FIN. `-0` y `-7` no son válidos.

## API

- `GET /api/health`: estado del motor.
- `GET /api/phases`: nombres de las ocho fases.
- `POST /api/machine`: acepta filas JSON de `data` e `instructions` de la interfaz y genera fuente en Rust antes de compilarla; también acepta `source`.
- `POST /api/compile`: acepta `source` de máquina.

Ejemplo mínimo de `POST /api/compile`:

```json
{"source":"000 0\n100 -9 999 999 999\n101 -8 000 000 000\n102 +9 000 000 000","inputs":[],"optimize":false}
```

La respuesta incluye la fuente traducida, diagnósticos por fase/localidad, tokens y traza completa del AFD (los self-loops consecutivos se representan en grupos reversibles), árbol sintáctico, informe semántico, cuádruplas antes y después de optimizar, palabras de objeto, salida y snapshots de la RAM de 1000 enteros. Las fases posteriores a un error se identifican como no ejecutadas. Cada programa tiene un límite de 10.000 pasos y el servidor limita cada cuerpo HTTP a 1 MiB.

## Alcance actual

El traductor implementado convierte las filas del editor a la fuente de máquina especificada y las procesa en el pipeline Rust. Las etapas paran ante errores. La validación semántica comprueba localidades, opcodes, operandos reservados y escrituras; el ensamblador verifica destinos de salto, caída secuencial y FIN. El generador produce palabras codificadas en la RAM y la VM las decodifica desde memoria para ejecutar. La optimización construye bloques, propaga constantes conservadoramente, elimina saltos falsos, código inalcanzable y asignaciones muertas demostrablemente no observables ni capaces de fallar; compacta el objeto y reubica destinos de salto. Conserva I/O, operaciones que puedan fallar y accesos vectoriales como barreras conservadoras. El informe muestra el antes/después, el motivo, bloques y localidades eliminadas. La interfaz ofrece localidades fantasma e inserción/borrado de filas, edición de signo/opcode/operandos, navegación a localidades y destinos, comentarios independientes, fases, fuente, ejecución paso a paso con pausa/velocidad/reinicio, consola y filas optimizadas atenuadas.

No se implementa ni se inventa sintaxis de alto nivel porque no forma parte del lenguaje definido. La optimización es conservadora: no aplica transformaciones a través de accesos vectoriales, I/O o instrucciones potencialmente fallidas; algunos valores no se pueden demostrar constantes y quedan sin optimizar. La traza del AFD mantiene todos los pasos; la agrupación de bucles consecutivos preserva caracteres, estados y columnas originales.
