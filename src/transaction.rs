use std::io::{Error, BufRead, Write};
use serde::{ser::{SerializeSeq, SerializeStruct}, Serialize, Serializer};
use sha2::{Digest, Sha256};

#[derive(Debug)]
pub struct Transaction {
    pub version: u32,
    pub inputs: Vec<TxIn>,
    pub outputs: Vec<TxOut>,
    pub lock_time: u32,
}

impl Transaction {
    pub fn compute_txid(&self) -> TxId {
        let mut txid_data = Vec::new();
        self.version.consensus_encode(&mut txid_data).expect("Failed to encode version");
        self.inputs.consensus_encode(&mut txid_data).expect("Failed to encode inputs");
        self.outputs.consensus_encode(&mut txid_data).expect("Failed to encode outputs");
        self.lock_time.consensus_encode(&mut txid_data).expect("Failed to encode lock_time");
        TxId::from_raw_transaction(txid_data)
    }
}

impl Serialize for Transaction {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut tx = s.serialize_struct("Transaction", 5)?;

        tx.serialize_field("transaction_id", &self.compute_txid())?;
        tx.serialize_field("version", &self.version)?;
        tx.serialize_field("inputs", &self.inputs)?;
        tx.serialize_field("outputs", &self.outputs)?;
        tx.serialize_field("lock_time", &self.lock_time)?;
        
        tx.end()
    }
}

#[derive(Debug)]
pub struct TxId([u8; 32]);

impl TxId {
    pub fn from_hash(bytes: [u8; 32]) -> TxId {
        TxId(bytes)
    }

    fn from_raw_transaction(tx: Vec<u8>) -> TxId {
        let mut hasher = Sha256::new();
        hasher.update(tx);
        let hash1 = hasher.finalize();

        let mut hasher = Sha256::new(); 
        hasher.update(hash1);
        let hash2 = hasher.finalize();

        TxId::from_hash(hash2.into())
    }
}

impl Serialize for TxId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut bytes = self.0.clone();
        bytes.reverse();
        s.serialize_str(&hex::encode(bytes))
    }
}

#[derive(Debug)]
pub struct TxIn {
    pub txid: TxId,
    pub output_index: u32,
    pub script_sig: String,
    pub witness: Witness,
    pub sequence: u32
}

impl Serialize for TxIn {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut txin = s.serialize_struct("TxIn", 5)?;
        txin.serialize_field("txid", &self.txid)?;
        txin.serialize_field("output_index", &self.output_index)?;
        txin.serialize_field("script_sig", &self.script_sig)?;
        if !self.witness.is_empty() {
            txin.serialize_field("witness", &self.witness)?;
        }
        txin.serialize_field("sequence", &self.sequence)?;
        txin.end()
    }
}

#[derive(Debug)]
pub struct Witness {
    content: Vec<Vec<u8>>
}

impl Witness {
    pub fn new() -> Self {
        Witness { content: vec![] }
    }
    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }
}

impl Serialize for Witness {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.content.len()))?;
        for item in &self.content {
            seq.serialize_element(&hex::encode(item))?;
        }
        seq.end()
    }
}

#[derive(Debug)]
pub struct Amount(u64);

impl Amount {
    pub fn from_sat(satoshi: u64) -> Amount {
        Amount(satoshi)
    }
}

trait BitcoinValue {
    fn to_btc(&self) -> f64;
}

impl BitcoinValue for Amount {
    fn to_btc(&self) -> f64 {
        self.0 as f64 / 100_000_000.0
    }
}

#[derive(Debug, Serialize)]
pub struct TxOut {
    #[serde(serialize_with = "as_btc")]
    pub amount: Amount,
    pub script_pubkey: String
}

fn as_btc<S: Serializer, T: BitcoinValue>(t: &T, s: S) -> Result<S::Ok, S::Error> {
    let btc = t.to_btc();
    s.serialize_f64(btc)
}

#[derive(Debug, Serialize)]
pub struct CompactSize(pub u64);

pub trait Decodable: Sized {
    fn consensus_decode<R:BufRead + ? Sized>(r: &mut R) -> Result<Self, Error>;
}

impl Decodable for u8 {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let mut buf = [0; 1];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(buf[0])
    }
}

impl Decodable for u16 {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let mut buf = [0; 2];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(u16::from_le_bytes(buf))
    }
}

impl Decodable for u32 {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let mut buf = [0; 4];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(u32::from_le_bytes(buf))
    }
}

impl Decodable for u64 {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let mut buf = [0; 8];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(u64::from_le_bytes(buf))
    }
}

impl Decodable for CompactSize {
    fn consensus_decode<R: BufRead + ?Sized>(r: &mut R) -> Result<Self, Error> {
        let n = u8::consensus_decode(r)?;

        match n {
            0xFD => {
                let value = u16::consensus_decode(r)?;
                Ok(CompactSize(value as u64))
            }
            0xFE => {
                let value = u32::consensus_decode(r)?;
                Ok(CompactSize(value as u64))
            }
            0xFF => {
                let value = u64::consensus_decode(r)?;
                Ok(CompactSize(value))
            },
            n => Ok(CompactSize(n as u64))
        }
    }
}

impl Decodable for String {
    fn consensus_decode<R: BufRead + ?Sized>(r: &mut R) -> Result<Self, Error> {
        let size = CompactSize::consensus_decode(r)?.0 as usize;
        let mut buf = vec![0; size];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(hex::encode(buf))
    }
}

impl Decodable for Amount {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let value = u64::consensus_decode(r)?;
        Ok(Amount::from_sat(value))
    }
}

impl Decodable for Vec<TxIn> {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let size = CompactSize::consensus_decode(r)?.0 as usize;
        let mut vec = Vec::with_capacity(size);
        for _ in 0..size {
            let txin = TxIn::consensus_decode(r)?;
            vec.push(txin);
        }
        Ok(vec)
    }
}

impl Decodable for TxIn {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let txid = TxId::consensus_decode(r)?;
        let output_index = u32::consensus_decode(r)?;
        let script_sig = String::consensus_decode(r)?;
        let sequence = u32::consensus_decode(r)?;
        let witness = Witness::new();
        Ok(TxIn { txid, output_index, script_sig, sequence, witness })
    }
}

impl Decodable for Witness {
    fn consensus_decode<R: BufRead + ?Sized>(r: &mut R) -> Result<Self, Error> {
        let mut witness_itesms = vec![];
        let count = CompactSize::consensus_decode(r)?;
        for _ in 0..count.0 {
            let item_size = CompactSize::consensus_decode(r)?.0 as usize;
            let mut item = vec![0; item_size];
            r.read_exact(&mut item).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
            witness_itesms.push(item);
        }
        Ok(Witness { content: witness_itesms })
    }
}

impl Decodable for TxId {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let mut buf = [0; 32];
        r.read_exact(&mut buf).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(TxId(buf))
    }
}

impl Decodable for Vec<TxOut> {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let size = CompactSize::consensus_decode(r)?.0 as usize;
        let mut vec = Vec::with_capacity(size);
        for _ in 0..size {
            let txout = TxOut::consensus_decode(r)?;
            vec.push(txout);
        }
        Ok(vec)
    }
}

impl Decodable for TxOut {
    fn consensus_decode<R: BufRead + ? Sized>(r: &mut R) -> Result<Self, Error> {
        let amount = Amount::consensus_decode(r)?;
        let script_pubkey = String::consensus_decode(r)?;
        Ok(TxOut { amount, script_pubkey })
    }
}

impl Decodable for Transaction {
    fn consensus_decode<R: BufRead + ?Sized>(r: &mut R) -> Result<Self, Error> {
        let version = u32::consensus_decode(r)?;
        let input_count = CompactSize::consensus_decode(r)?.0;

        let mut inputs = Vec::new();

        if input_count == 0 {
            let segwit_flag = u8::consensus_decode(r)?;
            if segwit_flag != 1 {
                return Err(Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("Invalid SegWit flag: {}", segwit_flag),
                ));
            }

            let count = CompactSize::consensus_decode(r)?.0;
            for _ in 0..count {
                inputs.push(TxIn::consensus_decode(r)?);
            }
        } else {
            for _ in 0..input_count {
                inputs.push(TxIn::consensus_decode(r)?);
            }
        }

        let outputs = Vec::<TxOut>::consensus_decode(r)?;

        if input_count == 0 {
            for txin in inputs.iter_mut() {
                txin.witness = Witness::consensus_decode(r)?;
            }
        }

        let lock_time = u32::consensus_decode(r)?;
        Ok(Transaction { version, inputs, outputs, lock_time })
    }
}

pub trait Encodable {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error>;
}

impl Encodable for u8 {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let len = w.write(&[*self]).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for u16 {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let b = self.to_le_bytes();
        let len = w.write(&b).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for u32 {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let b = self.to_le_bytes();
        let len = w.write(&b).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for u64 {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let b = self.to_le_bytes();
        let len = w.write(&b).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for [u8; 32] {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let len = w.write(self).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for String {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let bytes = hex::decode(self).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        let size = CompactSize(bytes.len() as u64);
        let mut total_len = size.consensus_encode(w)?;
        total_len += w.write(&bytes).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(total_len)
    }
}

impl Encodable for CompactSize {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let n = self.0;
        if n < 0xFD {
            let len = (n as u8).consensus_encode(w)?;
            Ok(len)
        } else if n <= 0xFFFF {
            let len = 0xFDu8.consensus_encode(w)?;
            let len2 = (n as u16).consensus_encode(w)?;
            Ok(len + len2)
        } else if n <= 0xFFFFFFFF {
            let len = 0xFEu8.consensus_encode(w)?;
            let len2 = (n as u32).consensus_encode(w)?;
            Ok(len + len2)
        } else {
            let len = 0xFFu8.consensus_encode(w)?;
            let len2 = n.consensus_encode(w)?;
            Ok(len + len2)
        }
    }
}

impl Encodable for Vec<TxIn> {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let size = CompactSize(self.len() as u64);
        let mut total_len = size.consensus_encode(w)?;
        for txin in self {
            total_len += txin.consensus_encode(w)?;
        }
        Ok(total_len)
    }
}

impl Encodable for TxIn {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let mut total_len = self.txid.consensus_encode(w)?;
        total_len += self.output_index.consensus_encode(w)?;
        total_len += self.script_sig.consensus_encode(w)?;
        total_len += self.sequence.consensus_encode(w)?;
        Ok(total_len)
    }
}

impl Encodable for TxId {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let mut reversed_bytes = self.0.clone();
        reversed_bytes.reverse();
        let len = w.write(&reversed_bytes).map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(len)
    }
}

impl Encodable for Vec<TxOut> {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let size = CompactSize(self.len() as u64);
        let mut total_len = size.consensus_encode(w)?;
        for txout in self {
            total_len += txout.consensus_encode(w)?;
        }
        Ok(total_len)
    }
}

impl Encodable for TxOut {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        let mut total_len = self.amount.consensus_encode(w)?;
        total_len += self.script_pubkey.consensus_encode(w)?;
        Ok(total_len)
    }
}

impl Encodable for Amount {
    fn consensus_encode<W: Write>(&self, w: &mut W) -> Result<usize, Error> {
        self.0.consensus_encode(w)
    }
}