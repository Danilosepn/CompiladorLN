# Guía de defensa

## Qué hace

La fuente de este compilador didáctico es el lenguaje de máquina por localidades definido en los documentos. La interfaz mantiene tablas de datos/instrucciones; Rust traduce esas filas a fuente plana, analiza esa misma fuente, genera cuádruplas y ejecuta la VM. No existe otra sintaxis de alto nivel y no se añade una sintaxis inventada.

## Organización de la memoria

- `000–099`: datos. Una declaración puede omitir el valor, en cuyo caso se inicializa a cero. La localidad `000` es la constante cero y no se escribe.
- `100`: separador obligatorio `-9 999 999 999`.
- `101–999`: instrucciones con signo y opcode, por ejemplo `101 + 1 003 005 003`; los espacios entre campos son opcionales. Los comentarios empiezan con `;`, `#` o `//`.

El programa original inicializa `i`, `n`, la suma, el promedio, un temporal y la base del vector; lee `n` y después sus valores; convierte negativos a positivos con resta; almacena y recorre `A[i]`; acumula y divide con truncamiento entero. Para `n=3` y los valores `4,-6,8`, imprime `6`. No se incluye `n` como elemento del vector.

## Ocho etapas del formato de máquina

1. **Preprocesamiento y DFA léxico:** separa comentarios, quita espacios del código, reconoce localidades/campos y registra transiciones del autómata. Errores de token impiden fases posteriores.
2. **Sintáctico descendente:** aplica las producciones de dato, delimitador e instrucción; construye un árbol sintáctico y exige datos antes del delimitador y un opcode con tres operandos por instrucción.
3. **Semántico:** valida rangos de memoria, operaciones soportadas, la constante 000, localidades únicas, los operandos reservados y el tipo de destino (dato o salto).
4. **Representación intermedia:** transforma las instrucciones validadas en cuádruplas y muestra el IR.
5. **Optimización de flujo:** identifica bloques básicos y sucesores; propaga constantes dentro de cada bloque (los valores iniciales de datos solo se conocen en el primero) y aplica identidades aritméticas seguras. Las ramas, I/O y accesos vectoriales cortan el análisis.
6. **Generación de código objeto:** codifica cada cuádrupla como una palabra de máquina y conserva su localidad.
7. **Ensamblado y verificación:** valida destinos de salto, caída secuencial y presencia de FIN (`+9`).
8. **Ejecución paso a paso en RAM:** carga las palabras de objeto en la RAM de 1000 celdas, las decodifica desde memoria y guarda snapshots para navegar paso a paso.

Las etapas se informan de forma incremental: si una falla, las posteriores se marcan como no ejecutadas. La UI muestra tokens, hasta 4.096 transiciones del AFD, árbol, validación, IR, informe de bloques/optimizaciones, objeto, verificaciones y traza de ejecución. La traza puede truncarse para inspección; el análisis completo continúa. El servidor limita el cuerpo HTTP a 1 MiB y la VM informa un error en fase 8 si el programa intenta exceder 10.000 pasos.

## Operaciones disponibles

`+0` mueve; `+1/-1` suman/restan; `+2/-2` multiplican/dividen con cociente entero; `+3/-3` elevan al cuadrado/calculan raíz entera; `+4/-4` saltan si los operandos son iguales/distintos; `+5/-5` saltan si el primero es mayor o igual/menor o igual que el segundo; `+6/-6` guardan/leen `A[i]` en dirección `base + 1 + contenido(i)`; `+7` incrementa `i` y salta si el nuevo valor cumple `i<n`; `+8` lee entrada; `-8` imprime; `+9` termina; `-9` solo se usa como delimitador. `-0` y `-7` son inválidos.

## Límites conocidos

El traductor cubre la serialización de las filas del editor al formato de máquina documentado, no una gramática de alto nivel. La optimización es conservadora y local: no elimina instrucciones ni realiza análisis global, y los accesos vectoriales/ramas son barreras. El análisis semántico aplica las reglas codificadas para el formato y el ISA descritos aquí; no pretende validar propiedades funcionales del algoritmo del usuario. La interfaz permite editar datos e instrucciones, insertar/borrar instrucciones, navegar por localidades y recorrer las fases y snapshots.
