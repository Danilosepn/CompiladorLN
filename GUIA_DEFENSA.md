# Guía de defensa

## Qué hace

La versión actual recibe un programa en formato de localidades, lo valida, representa las instrucciones como cuádruplas y las ejecuta en una máquina virtual Rust con 1000 enteros de memoria.

## Organización de la memoria

- `000–099`: datos. La localidad `000` es la constante cero y no se escribe.
- `100`: separador obligatorio `-9 999 999 999`.
- `101–999`: instrucciones, como `101 +1 003 005 003`.

El caso de ejemplo toma `n` por separado y almacena los siguientes `n` valores en un vector. Después recorre el vector, calcula sus valores absolutos como raíz del cuadrado, acumula y realiza división entera.

## Ocho fases

1. **Léxico:** reconoce localizaciones, enteros y códigos de operación.
2. **Sintáctico:** verifica formato de línea y delimitador.
3. **Semántico:** valida códigos, operandos y destinos.
4. **Intermedia:** representa instrucciones como cuádruplas.
5. **Optimización:** aplica identidades aritméticas locales sin cambiar direcciones.
6. **Generación:** prepara el objeto de la VM.
7. **Ensamblado:** comprueba direcciones y destinos de salto.
8. **Ejecución:** evalúa instrucciones y guarda snapshots de RAM.

## Operaciones disponibles

`+0` mueve; `+1` suma; `-1` resta; `+2` multiplica; `-2` divide con cociente entero; `+3` eleva al cuadrado; `-3` calcula raíz entera; `+4/-4` saltan si los operandos son iguales/distintos; `+5/-5` saltan si el primero es mayor/menor; `+6/-6` guardan/leen el vector; `+7` incrementa y salta mientras `i<n`; `+8` lee entrada; `-8` imprime; `+9` termina.

## Límites conocidos

Esto aún no completa la reconstrucción solicitada: falta traducir todas las variantes de pseudolenguaje fuente, demostrar que las condiciones/restricciones de salto coinciden con las tablas originales, ampliar la validación semántica y desarrollar optimizaciones globales. El optimizador actual solo realiza identidades locales. La guía debe presentarse como documentación del alcance implementado, no como prueba de compatibilidad total con los adjuntos.
