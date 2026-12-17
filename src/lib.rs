use self::transaction::{Decodable, Transaction};
mod transaction;


/*fn read_compact_size(transaction_bytes: &mut &[u8]) -> Result<u64, Error> {
    let mut compact_size = [0_u8; 1];
    transaction_bytes.read_exact(&mut compact_size)?;

    match compact_size[0] {
        0..=252 => Ok(compact_size[0] as u64),
        253 => {
            let mut buffer = [0; 2];
            transaction_bytes.read_exact(&mut buffer)?;
            Ok(u16::from_le_bytes(buffer) as u64)
        }
        254 => {
            let mut buffer = [0; 4];
            transaction_bytes.read_exact(&mut buffer)?;
            Ok(u32::from_le_bytes(buffer) as u64)
        }
        255 => {
            let mut buffer = [0; 8];
            transaction_bytes.read_exact(&mut buffer)?;
            Ok(u64::from_le_bytes(buffer))
        }
    }
}


fn read_u32(transaction_bytes: &mut &[u8]) -> Result<u32, Error> {
    let mut buffer = [0; 4];
    transaction_bytes.read_exact(&mut buffer)?;
    Ok(u32::from_le_bytes(buffer))
}

fn read_amount(transaction_bytes: &mut &[u8]) -> Result<Amount, Error> {
    let mut buffer = [0; 8];
    transaction_bytes.read_exact(&mut buffer)?;
    Ok(Amount::from_sat(u64::from_le_bytes(buffer)))
}

fn read_txid(transaction_bytes: &mut &[u8]) -> Result<Txid, Error> {
    let mut buffer = [0; 32];
    transaction_bytes.read_exact(&mut buffer)?;
    Ok(Txid::from_bytes(buffer))
}

fn read_script(transaction_bytes: &mut &[u8]) -> Result<String, Error> {
    let script_size = read_compact_size(transaction_bytes)? as usize;
    let mut buffer = vec![0_u8; script_size];
    transaction_bytes.read_exact(&mut buffer)?;
    Ok(hex::encode(buffer))
}

fn hash_raw_transaction(raw_transacion: &[u8])-> Txid {

}*/

pub fn decode(transaction_hex: String) -> Result<String, Box<dyn std::error::Error>> {
    let transaction_bytes = hex::decode(transaction_hex).map_err(|e| format!("Invalid hex data: {}", e))?;
    let transaction = Transaction::consensus_decode(&mut transaction_bytes.as_slice())?;
    /*let mut bytes_slice = transaction_bytes.as_slice();
    let version = read_u32(&mut bytes_slice)?;

    // En una transacción SegWit, el primer 0x00 es el marcador
    // y el siguiente byte 0x01 es la bandera.
    let marker_or_input_length = read_compact_size(&mut bytes_slice)?;
    let input_length = if marker_or_input_length == 0 {
        let _flag = read_compact_size(&mut bytes_slice)?;
        read_compact_size(&mut bytes_slice)?
    } else {
        marker_or_input_length
    };

    let mut inputs = vec![];

    for _ in 0..input_length {
        let txid = read_txid(&mut bytes_slice)?;
        let output_index = read_u32(&mut bytes_slice)?;
        let script_sig = read_script(&mut bytes_slice)?; 
        let sequence = read_u32(&mut bytes_slice)?;

        inputs.push(Input {
            txid,
            output_index,
            script_sig,
            sequence
        });
    }

    let output_length = read_compact_size(&mut bytes_slice)?;
    let mut outputs = vec![];

    for _ in 0..output_length {
        let amount = read_amount(&mut bytes_slice)?;
        let script_pubkey = read_script(&mut bytes_slice)?;

        outputs.push(Output {
            amount,
            script_pubkey
        });
    }

    let lock_time = read_u32(&mut bytes_slice)?;
    let transaction_id = hash_raw_transaction(&transaction_bytes);
    
    let transaction = Transaction {
        version,
        inputs,
        outputs,
        lock_time,
        transaction_id
    };
    */
    Ok(serde_json::to_string_pretty(&transaction)?)
}