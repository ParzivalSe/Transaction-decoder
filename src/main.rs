use clap::Parser;

#[derive(Parser)]
#[command(name = "Transaction Decoder", version = "1.0", author = "D", about = "Bitcoin Transaction Decoder")]
struct Cli {
    #[arg(
        required = true,
        help = "(String, required) Raw transaction hex"
    )]
    transaction_hex: String,
}

fn main() {
    //let transaction_hex = "020000000001010000000000000000000000000000000000000000000000000000000000000000ffffffff1d03e553520b2f42434d76352e332e302f040000002c0000001ebe000000ffffffff02950000000000000016001474d7268366fb174e749a83f5b96ddb84b66d1ad90000000000000000266a24aa21a9ede2f61c3f71d1defd3fa999dfa36953755c690689799962b48bebd836974e8cf90120000000000000000000000000000000000000000000000000000000000000000000000000";
    let cli = Cli::parse();

    match transaction_decoder::decode(cli.transaction_hex) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("Error decoding transaction: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_compact_size() {
        let bytes = [0x01];
        let mut slice = &bytes[..];
        assert_eq!(read_compact_size(&mut slice), 1); 
    }
}