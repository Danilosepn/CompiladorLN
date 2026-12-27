# Guía de defensa

## Qué hace

La fuente de este compilador didáctico es el lenguaje de máquina por localidades definido en los documentos. La interfaz mantiene tablas de datos/instrucciones; Rust traduce esas filas a fuente plana, analiza esa misma fuente, genera cuádruplas y ejecuta la VM. No existe otra sintaxis de alto nivel y no se añade una sintaxis inventada.

## Organización de la memoria

- `000–099`: datos. Una declaración puede omitir el valor, en cuyo caso se inicializa a cero. La localidad `000` es la constante cero y no se escribe.
- `100`: separador obligatorio `-9 999 999 999`.
- `101–999`: instrucciones con signo y opcode, por ejemplo `101 + 1 003 005 003`; los espacios entre campos son opcionales. Los comentarios empiezan con `;`, `#` o `//`.

El programa original inicializa `i`, `n`, la suma, el promedio, un temporal y la base del vector; lee `n` y después sus valores; convierte negativos a positivos con resta; almacena y recorre `A[i]`; acumula y divide con truncamiento entero. Para `n=3` y los valores `4,-6,8`, imprime `6`. No se incluye `n` como elemento del vector.

## Ocho etapas del formato de máquina

1. **Léxico:** reconoce localidades y valores enteros; los errores de token impiden fases posteriores.
2. **Sintáctico:** exige filas de datos antes del delimitador, un delimitador exacto y filas de instrucción con signo, opcode y tres operandos de tres dígitos.
3. **Semántico:** valida rangos de memoria, operaciones soportadas, la constante 000, localidades únicas y los operandos reservados para cero.
4. **Intermedia:** convierte las instrucciones validadas a cuádruplas.
5. **Optimización:** aplica identidades aritméticas locales sin cambiar direcciones.
6. **Generación:** produce la representación de objeto de la VM a partir de las cuádruplas.
7. **Ensamblado:** valida destinos de salto, caída secuencial y presencia de FIN (`+9`).
8. **Ejecución:** ejecuta la VM y guarda estados de RAM para navegar paso a paso.

Las etapas se informan de forma incremental: si una falla, las posteriores se marcan como no ejecutadas. El servidor limita el cuerpo HTTP a 1 MiB y la VM informa un error en fase 8 si el programa intenta exceder 10.000 pasos.

## Operaciones disponibles

`+0` mueve; `+1/-1` suman/restan; `+2/-2` multiplican/dividen con cociente entero; `+3/-3` elevan al cuadrado/calculan raíz entera; `+4/-4` saltan si los operandos son iguales/distintos; `+5/-5` saltan si el primero es mayor o igual/menor o igual que el segundo; `+6/-6` guardan/leen `A[i]` en dirección `base + 1 + contenido(i)`; `+7` incrementa `i` y salta si el nuevo valor cumple `i<n`; `+8` lee entrada; `-8` imprime; `+9` termina; `-9` solo se usa como delimitador. `-0` y `-7` son inválidos.

## Límites conocidos

El traductor cubre la serialización de las filas del editor al formato de máquina documentado, no una gramática de alto nivel. La optimización solo realiza identidades locales, no optimizaciones globales. La interfaz ahora muestra la fuente generada por Rust; aún queda cotejar visualmente todos sus detalles con el documento de diseño y separar las observaciones no normativas del ISA cuando se revise el adjunto completo.
