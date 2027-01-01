# Guía de defensa

## Qué hace

La fuente de este compilador didáctico es el lenguaje de máquina por localidades definido en los documentos. La interfaz mantiene tablas de datos/instrucciones; Rust traduce esas filas a fuente plana, analiza esa misma fuente, genera cuádruplas y ejecuta la VM. No existe otra sintaxis de alto nivel y no se añade una sintaxis inventada.

## Organización de la memoria

- `000–099`: datos. Una declaración puede omitir el valor, en cuyo caso se inicializa a cero. La localidad `000` es la constante cero y no se escribe.
- `100`: separador obligatorio `-9 999 999 999`.
- `101–999`: instrucciones con signo y opcode, por ejemplo `101 + 1 003 005 003`; los espacios entre campos son opcionales. Los comentarios empiezan con `;`, `#` o `//`.

El programa original inicializa `i`, `n`, la suma, el promedio, un temporal y la base del vector; lee `n` y después sus valores; convierte negativos a positivos con resta; almacena y recorre `A[i]`; acumula y divide con truncamiento entero. Para `n=3` y los valores `4,-6,8`, imprime `6`. No se incluye `n` como elemento del vector.

## Ocho etapas del formato de máquina

1. **Preprocesamiento y DFA léxico:** separa comentarios, quita espacios del código, reconoce localidades/campos y registra todas las transiciones del autómata. Para presentar un recorrido largo, puede agrupar caracteres consecutivos que permanecen en el mismo estado; la UI los expande con sus columnas originales. Errores de token impiden fases posteriores.
2. **Sintáctico descendente:** aplica las producciones de dato, delimitador e instrucción; construye un árbol sintáctico y exige datos antes del delimitador y un opcode con tres operandos por instrucción.
3. **Semántico:** valida rangos de memoria, operaciones soportadas, la constante 000, localidades únicas, los operandos reservados y el tipo de destino (dato o salto).
4. **Representación intermedia:** transforma las instrucciones validadas en cuádruplas y muestra el IR.
5. **Optimización de flujo:** identifica bloques básicos y sucesores; propaga constantes con cautela; evalúa saltos demostrablemente constantes; elimina código inalcanzable y asignaciones muertas cuyo resultado no se usa y cuya ejecución no puede fallar. Preserva I/O, operaciones potencialmente fallidas y accesos vectoriales. Si se eliminan instrucciones, compacta el objeto y reubica destinos; el informe detalla el antes/después y cada motivo.
6. **Generación de código objeto:** codifica cada cuádrupla como una palabra de máquina y mantiene el vínculo entre la localidad compactada de RAM y la localidad original del editor.
7. **Ensamblado y verificación:** valida destinos de salto, caída secuencial y presencia de FIN (`+9`).
8. **Ejecución paso a paso en RAM:** carga las palabras de objeto en la RAM de 1000 celdas, las decodifica desde memoria y guarda snapshots para navegar paso a paso.

Las etapas se informan de forma incremental: si una falla, las posteriores se marcan como no ejecutadas. La UI muestra tokens, traza completa del AFD, árbol, validación, IR, informe de bloques/optimizaciones, objeto, verificaciones y traza de ejecución. La interfaz permite insertar o borrar filas de datos e instrucciones, editar signo/opcode/operandos y comentarios, saltar a localidades y destinos, y añadir comentarios independientes que no consumen localidad. El panel de ejecución muestra salida de consola y RAM, permite avanzar/retroceder, pausar, cambiar velocidad y reiniciar; las filas eliminadas por optimización quedan atenuadas con su motivo. El servidor limita el cuerpo HTTP a 1 MiB y la VM informa un error en fase 8 si el programa intenta exceder 10.000 pasos.

## Operaciones disponibles

`+0` mueve; `+1/-1` suman/restan; `+2/-2` multiplican/dividen con cociente entero; `+3/-3` elevan al cuadrado/calculan raíz entera; `+4/-4` saltan si los operandos son iguales/distintos; `+5/-5` saltan si el primero es mayor o igual/menor o igual que el segundo; `+6/-6` guardan/leen `A[i]` en dirección `base + 1 + contenido(i)`; `+7` incrementa `i` y salta si el nuevo valor cumple `i<n`; `+8` lee entrada; `-8` imprime; `+9` termina; `-9` solo se usa como delimitador. `-0` y `-7` son inválidos.

## Límites conocidos

El traductor cubre la serialización de las filas del editor al formato de máquina documentado, no una gramática de alto nivel. La optimización sigue siendo conservadora: no demuestra constantes a través de barreras vectoriales o de I/O y mantiene operaciones cuya seguridad no puede probar. El análisis semántico aplica las reglas codificadas para el formato y el ISA descritos aquí; no pretende validar propiedades funcionales del algoritmo del usuario.
