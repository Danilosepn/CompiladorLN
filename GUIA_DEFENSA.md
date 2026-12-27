# Guía de defensa

## Qué hace

La versión actual recibe un programa en formato de localidades, lo valida, representa las instrucciones como cuádruplas y las ejecuta en una máquina virtual Rust con 1000 enteros de memoria.

## Organización de la memoria

- `000–099`: datos. La localidad `000` es la constante cero y no se escribe.
- `100`: separador obligatorio `-9 999 999 999`.
- `101–999`: instrucciones, como `101 +1 003 005 003`.

El caso de ejemplo toma `n` por separado y almacena los siguientes `n` valores en un vector. Después recorre el vector, calcula sus valores absolutos como raíz del cuadrado, acumula y realiza división entera.

## Ocho etapas del formato de máquina

1. **Léxico:** reconoce localidades y valores enteros; los errores de token impiden fases posteriores.
2. **Sintáctico:** exige filas de datos antes del delimitador, un delimitador exacto y filas de instrucción de cinco campos.
3. **Semántico:** valida rangos de memoria, operaciones soportadas, la constante 000 y unicidad de localidades.
4. **Intermedia:** convierte las instrucciones validadas a cuádruplas.
5. **Optimización:** aplica identidades aritméticas locales sin cambiar direcciones.
6. **Generación:** produce la representación de objeto de la VM a partir de las cuádruplas.
7. **Ensamblado:** valida destinos de salto, caída secuencial y presencia de FIN (`+9`).
8. **Ejecución:** ejecuta la VM y guarda estados de RAM para navegar paso a paso.

Las etapas se informan de forma incremental: si una falla, las posteriores se marcan como no ejecutadas. El servidor limita el cuerpo HTTP a 1 MiB y la VM corta el programa luego de 1.000 pasos para proteger recursos; el límite se informa como error en fase 8.

## Operaciones disponibles

`+0` mueve; `+1` suma; `-1` resta; `+2` multiplica; `-2` divide con cociente entero; `+3` eleva al cuadrado; `-3` calcula raíz entera; `+4/-4` saltan si los operandos son iguales/distintos; `+5/-5` saltan si el primero es mayor/menor; `+6/-6` guardan/leen el vector; `+7` incrementa y salta mientras `i<n`; `+8` lee entrada; `-8` imprime; `+9` termina.

## Límites conocidos

Esto aún no completa la reconstrucción solicitada: falta traducir el pseudolenguaje fuente, demostrar que las condiciones y restricciones de cada opcode coinciden con las tablas originales, e implementar optimizaciones más allá de identidades locales. El adjunto original no está disponible en este checkout para verificar las asignaciones de salto. La interfaz funciona con el formato de máquina, pero su verificación visual integral contra el diseño adjunto sigue pendiente. Presenta esta guía como documentación del alcance implementado, no como prueba de compatibilidad total con los documentos originales.
