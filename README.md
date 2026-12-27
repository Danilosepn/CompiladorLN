# CompiladorLN

Compilador didáctico escrito en Rust. El backend procesa una máquina educativa con `int[1000]`, datos en 000-099, delimitador en 100 e instrucciones desde 101. La interfaz conserva HTML/CSS/JS.

## Ejecución

### macOS / Linux

```bash
cargo run
```

Abre `http://localhost:8080`. Puedes cambiar el puerto:

```bash
PORT=3000 cargo run
```

### Windows (PowerShell)

```powershell
$env:PORT="8080"
cargo run
```

Abre `http://localhost:8080`.

## Prueba rápida

```text
000 0
002 3
003 0
004 0
005 0
006 6
007 4
008 -6
009 8
100 -9 999 999 999
101 +8 000 000 002
102 +8 000 000 007
103 +8 000 000 008
104 +8 000 000 009
105 -6 006 001 005
106 +3 005 000 005
107 -3 005 000 005
108 +1 003 005 003
109 +7 001 002 105
110 -2 003 002 004
111 -8 004 000 000
112 +9 000 000 000
```

La ejecución con entradas `3,4,-6,8` imprime `6`, con y sin optimización.

## API

`GET /api/health`

Respuesta: estado del motor.

`POST /api/machine`

```json
{"source":"000 0\n002 3\n003 0\n004 0\n005 0\n006 6\n007 4\n008 -6\n009 8\n100 -9 999 999 999\n101 +8 000 000 002\n102 +8 000 000 007\n103 +8 000 000 008\n104 +8 000 000 009\n105 -6 006 001 005\n106 +3 005 000 005\n107 -3 005 000 005\n108 +1 003 005 003\n109 +7 001 002 105\n110 -2 003 002 004\n111 -8 004 000 000\n112 +9 000 000 000","inputs":[3,4,-6,8],"optimize":false}
```

Devuelve el resultado de cada una de las ocho etapas, datos, cuádruplas, objeto, estados de RAM y salida. Las etapas posteriores se marcan como no ejecutadas cuando falla una etapa previa; la fase de ensamblado rechaza saltos sin destino y huecos en la caída secuencial. La VM limita cada programa a 1.000 pasos para evitar ciclos sin fin y el servidor acepta cuerpos HTTP de hasta 1 MiB.

`POST /api/compile` requiere el campo `source` con texto en formato de localidades. `POST /api/machine` también admite `data` e `instructions` como arreglos JSON, que es lo que usa el editor.

## Formato de máquina/RAM

- localidades `000`–`099`: datos;
- localidad `100`: delimitador `-9 999 999 999`;
- instrucciones desde `101`: `localidad operación operando1 operando2 resultado`.

Cada fila de datos contiene localidad y valor; el delimitador debe aparecer una sola vez antes del código, y cada instrucción debe tener cinco campos. Se admiten comentarios `#` y `//`.

Ejemplo del caso vectorial:

```text
000 3
001 4
002 -6
003 8
100 -9 999 999 999
101 +3 007 000 010
102 -3 010 000 011
103 -8 011 000 000
104 +9 000 000 000
```

Las operaciones implementadas incluyen movimiento `+0`, suma `+1`, producto `+2`, cuadrado `+3`, raíz `-3`, resta `-1`, división entera `-2`, saltos condicionales `+4/-4/+5/-5`, acceso vectorial `+6/-6`, incremento/salto `+7`, lectura `+8`, fin `+9` y escritura `-8`. `+4` salta cuando los operandos son iguales; `-4`, distintos; `+5`, primero mayor; `-5`, primero menor.

## Arquitectura

- `src/machine.rs`: análisis de filas, validación, cuádruplas, optimización local y VM.
- `src/main.rs`: servidor HTTP mínimo y archivos estáticos.
- `web/`: interfaz HTML/CSS/JS.

## Alcance pendiente

La ruta actual procesa directamente el formato de localidades; todavía no traduce el pseudolenguaje fuente del adjunto. Las ocho fases son etapas concretas para ese formato, pero no ocho compiladores independientes ni un pipeline de traducción desde lenguaje fuente. La optimización se limita a identidades aritméticas locales. Las condiciones exactas de cada salto y restricciones extendidas deben cotejarse con el documento original antes de declarar compatibilidad total.
