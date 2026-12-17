# Conceptos de Rust aprendidos en el proyecto

Este documento resume qué conceptos aparecen en el proyecto y para qué se utilizan. No pretende explicar todo el lenguaje, sino relacionar las ideas principales con el código real.

## Módulos y organización

```rust
mod transaction;
```

Sirve para dividir el programa en archivos y mantener separadas las responsabilidades. `lib.rs` expone la API pública, `main.rs` controla el comando y `transaction.rs` contiene el modelo Bitcoin.

## Struct y constructores

Las `struct` representan datos relacionados:

- `Transaction`: la transacción completa.
- `TxIn`: una entrada gastada.
- `TxOut`: una salida creada.
- `TxId`: el identificador calculado.
- `Witness`: los datos adicionales de una entrada SegWit.
- `Amount`: la cantidad expresada en satoshis.

Campos como `pub` permiten utilizarlos desde otros módulos. Métodos como `TxId::from_raw_transaction` y `Amount::from_sat` ayudan a crear valores de manera controlada.

## Traits

Un trait define una capacidad que diferentes tipos pueden implementar.

- `Serialize`: permite convertir tipos propios a JSON mediante Serde.
- `Decodable`: indica que un tipo puede leerse desde una secuencia de bytes.
- `Encodable`: indica que un tipo puede escribirse en formato de consenso.
- `BitcoinValue`: permite convertir cantidades a BTC para su representación.

El proyecto implementa estos traits para tipos primitivos como `u32` y para tipos propios como `Transaction` y `CompactSize`. Esto permite reutilizar la misma operación de lectura o escritura con distintos tipos.

## Implementación de métodos

```rust
impl Transaction {
    pub fn compute_txid(&self) -> TxId {
        // ...
    }
}
```

`impl` añade métodos a una estructura. `&self` permite leer la estructura sin apropiarse de ella. El método `compute_txid` necesita información de la transacción, pero no debe modificarla.

## Result y manejo de errores

`Result<T, E>` representa una operación que puede terminar correctamente o con un error. `Ok(valor)` expresa éxito y `Err(error)` expresa fallo.

El proyecto utiliza esto al:

- Decodificar hexadecimal.
- Leer bytes incompletos o inválidos.
- Encontrar un marcador SegWit incorrecto.
- Serializar JSON.

`?` propaga el error hacia la función llamadora, evitando escribir repetidamente bloques `match`.

## Tipos genéricos y límites

```rust
fn consensus_decode<R: BufRead + ?Sized>(r: &mut R)
```

Este ejemplo utiliza un tipo genérico `R`. No se obliga a que sea una implementación concreta de lector: puede ser cualquier tipo que cumpla el trait `BufRead`.

`?Sized` indica que `R` tampoco tiene por qué tener un tamaño conocido en tiempo de compilación. Es una forma flexible de trabajar con lectores de datos.

## Slice y vectores

- `&[u8]`: vista sobre una secuencia de bytes sin copiarla.
- `Vec<u8>`: colección de bytes con propiedad y capacidad de crecer.
- `Vec<T>`: colección de entradas o salidas.

Las entradas se leen de forma incremental y se almacenan en vectores para procesarlas todas dentro de la transacción.

## Lectura de bytes

`BufRead::read_exact` intenta llenar el buffer solicitado. Si quedan menos bytes de los esperados, devuelve un error y evita interpretar datos incompletos.

Las funciones `to_le_bytes` y `from_le_bytes` convierten números hacia y desde little-endian, que es el orden utilizado por Bitcoin en varios campos.

## CompactSize

`CompactSize` representa números cuya longitud puede ser de 1, 3, 5 o 9 bytes según su valor. La implementación usa rangos para elegir la representación adecuada al decodificar y al codificar.

Es un ejemplo práctico de codificación variable y de coincidencia con `match`.

## Match y patrones

```rust
match n {
    0xFD => { /* ... */ }
    0xFE => { /* ... */ }
    0xFF => { /* ... */ }
    n => Ok(CompactSize(n as u64)),
}
```

`match` permite ejecutar una rama distinta según el valor recibido. Los patrones hacen explícitos los casos especiales y el caso general.

## Conversiones de tipos

Rust no convierte automáticamente todos los tipos. El proyecto usa conversiones como:

- `n as u64` para ampliar un número sin perder rango.
- `value as usize` para convertir una longitud en un índice compatible con vectores.
- `hex::decode` para pasar de texto hexadecimal a bytes.
- `hex::encode` para realizar la conversión inversa.

Estas conversiones deben realizarse con cuidado: una entrada excesiva podría no caber en el tipo destino.

## Pertenencia y préstamos

Una variable puede tener un único propietario a la vez. Las referencias permiten prestar temporalmente el valor:

- `&self` presta el objeto de forma inmutable.
- `&mut R` presta un lector para modificar o avanzar su posición.
- `&Vec<TxIn>` presta una colección sin consumirla.

Este sistema permite evitar copias innecesarias y detecta conflictos de acceso durante la compilación.

## Iteradores y bucles

`for` recorre colecciones existentes y también puede repetir una operación un número determinado de veces:

```rust
for txin in inputs.iter_mut() {
    // modifica cada entrada
}
```

`iter_mut` permite modificar cada elemento mientras se recorre. `Vec::with_capacity` reserva memoria inicial cuando se conoce aproximadamente el tamaño esperado.

## Derivación de traits

```rust
#[derive(Debug)]
#[derive(Debug, Serialize)]
```

La derivación genera implementaciones automáticas. `Debug` permite mostrar valores con formatos de depuración. `Serialize` hace que Serde pueda convertir una estructura a JSON, evitando escribir manualmente toda la lógica.

## Serialización personalizada

A veces derivar `Serialize` no basta. El proyecto implementa manualmente `Serialize` para:

- Controlar el número y nombre de los campos.
- Calcular el txid antes de incluirlo.
- Convertir satoshis a BTC.
- Invertir bytes cuando se necesita la representación hexadecimal externa.
- Omitir el campo witness si está vacío.

Esto demuestra que Serde permite separar el modelo interno de la forma pública del JSON.

## Clonación y reversión de bytes

`clone` crea una copia de los bytes del txid antes de invertir su orden. Se hace una copia para no alterar el identificador almacenado internamente.

Bitcoin trabaja internamente con bytes en cierto orden y los usuarios suelen verlos en sentido inverso; invertir permite generar esa representación legible.

## Hashing

`Sha256::new`, `update` y `finalize` permiten calcular un hash incrementalmente. Para el txid se aplica SHA-256 dos veces sobre los datos codificados.

Este proceso combina Rust con el concepto Bitcoin de hash doble sin delegarlo a una dependencia externa de Bitcoin.

## CLI con Clap

`#[derive(Parser)]` convierte una estructura en la definición de los argumentos aceptados por el programa.

Clap permite declarar:

- El nombre y la descripción del comando.
- Argumentos obligatorios.
- Texto de ayuda.
- Versión y autor.

Al llamar a `Cli::parse()`, el programa analiza los argumentos recibidos y muestra automáticamente errores o ayuda.

## Librería y binario

El proyecto contiene código ejecutable y una librería:

- `main.rs` pertenece al binario.
- `lib.rs` expone `decode` a cualquier otro código Rust que quiera reutilizarlo.

Esta separación permite comprobar la lógica desde pruebas o reutilizarla sin depender de la interfaz de terminal.

## Manejo de errores con cadenas

En `decode`, `hex::decode(...)` puede producir un error. `map_err` transforma ese error en un mensaje más adecuado para el usuario y devuelve una cadena en el formato `Invalid hex data: ...`.

El tipo `Box<dyn std::error::Error>` permite devolver errores de varias implementaciones concretas mediante una única firma.

## Resumen de funciones importantes

- `decode`: recibe el hexadecimal, llama al decodificador y devuelve una cadena JSON.
- `Transaction::compute_txid`: codifica los datos necesarios y calcula el identificador.
- `Transaction::consensus_decode`: construye una transacción leyendo su versión, entradas, salidas y lock time.
- `TxIn::consensus_decode`: lee txid anterior, índice, script, secuencia y datos asociados.
- `Witness::consensus_decode`: lee una lista de elementos binarios usados por SegWit.
- `CompactSize::consensus_decode`: interpreta los distintos tamaños posibles de una cantidad de elementos.
- `as_btc`: adapta el tipo `Amount` a una representación decimal antes de serializarlo.
