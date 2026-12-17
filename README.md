# Transaction Decoder

Herramienta de línea de comandos escrita en Rust que recibe una transacción de Bitcoin en formato hexadecimal y genera una representación legible en JSON.

El proyecto forma parte del proceso de aprendizaje del curso [Introducción a Rust](https://btcdemy.thinkific.com/courses/intro-to-rust) de BTCDemy y aplica Rust a conceptos básicos de Bitcoin: estructura de transacciones, serialización en formato de consenso, identificadores, scripts y transacciones SegWit.

## Qué hace

El programa:

1. Recibe una transacción hex sin espacios.
2. Convierte el hexadecimal a bytes.
3. Analiza los datos siguiendo el formato de una transacción Bitcoin.
4. Detecta transacciones normales y transacciones SegWit.
5. Calcula el identificador de la transacción.
6. Muestra por consola una versión JSON con la información principal.

La salida incluye:

- `transaction_id`: identificador calculado de la transacción.
- `version`: versión del formato de transacción.
- `inputs`: txid anterior, índice de salida, script de firma, testigo y secuencia.
- `outputs`: cantidad en BTC y script público.
- `lock_time`: altura o tiempo de bloqueo configurado.

## Requisitos

- Rust y Cargo con soporte para la edición 2024.
- Conexión a Internet solo si las dependencias deben descargarse la primera vez.

Comprueba la instalación con:

```bash
rustc --version
cargo --version
```

## Compilación y ejecución

Desde la raíz del proyecto:

```bash
cargo build
cargo run -- '<TRANSACCION_HEX>'
```

Ejemplo con una transacción de prueba:

```bash
cargo run -- '020000000001010000000000000000000000000000000000000000000000000000000000000000ffffffff1d03e553520b2f42434d76352e332e302f040000002c0000001ebe000000ffffffff02950000000000000016001474d7268366fb174e749a83f5b96ddb84b66d1ad90000000000000000266a24aa21a9ede2f61c3f71d1defd3fa999dfa36953755c690689799962b48bebd836974e8cf90120000000000000000000000000000000000000000000000000000000000000000000000000'
```

También puedes ejecutar el binario generado:

```bash
./target/debug/transaction-decoder '<TRANSACCION_HEX>'
```

## Estructura del proyecto

```text
src/
├── main.rs         Punto de entrada y configuración de CLI con Clap
├── lib.rs          Función pública de decodificación y conexión con el modelo
└── transaction.rs  Tipos Bitcoin, lectura/escritura y serialización
```

### Archivos principales

- `main.rs`: usa `clap::Parser` para recibir el hexadecimal como argumento obligatorio.
- `lib.rs`: convierte el hexadecimal en bytes, llama al decodificador y transforma el resultado en JSON.
- `transaction.rs`: contiene las estructuras `Transaction`, `TxIn`, `TxOut`, `TxId`, `Witness` y `Amount`, además de los métodos para codificar y decodificar datos.

## Dependencias

- **clap**: construye la interfaz de línea de comandos y valida los argumentos.
- **hex**: convierte entre hexadecimal y bytes.
- **serde / serde_json**: permite definir cómo se serializa el modelo y producir JSON legible.
- **sha2**: implementa las dos funciones SHA-256 usadas para calcular el identificador.

## Conceptos Bitcoin presentes

- Números codificados en formato little-endian.
- Tamaños variables mediante CompactSize.
- Entradas y salidas de una transacción.
- Outpoints mediante txid e índice de salida.
- Scripts representados como datos hexadecimales.
- Cantidades almacenadas internamente en satoshis.
- Marcador y bandera de SegWit.
- Datos Witness asociados a las entradas.
- Hash doble SHA-256 para obtener el identificador.

## Limitaciones actuales

- El programa decodifica datos locales; no consulta una API ni una red Bitcoin.
- No valida la transacción contra el consenso de toda la red.
- La entrada debe estar escrita como hexadecimal válido.
- El cálculo del identificador usa la serialización implementada por el proyecto y aún no se han incorporado todas las variantes de serialización de una transacción SegWit.

## Pruebas

Ejecuta la suite de pruebas con:

```bash
cargo test
```
