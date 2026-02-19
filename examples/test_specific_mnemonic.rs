use bip39::Mnemonic;
use bitcoin::bip32::Xpriv;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;

fn main() {
    // Test the specific mnemonic provided by the user
    let mnemonic_str = "gasp lake pig actress offer van squirrel keep mirror fatal fee forward";

    println!("Testing Specific Mnemonic");
    println!("=========================\n");

    println!("Mnemonic:");
    println!("{}\n", mnemonic_str);

    // Parse the mnemonic
    let mnemonic = match Mnemonic::parse(mnemonic_str) {
        Ok(m) => {
            println!("✓ Mnemonic is valid BIP39\n");
            m
        },
        Err(e) => {
            println!("✗ Invalid mnemonic: {:?}", e);
            return;
        }
    };

    // Generate seed (with no passphrase)
    let seed = mnemonic.to_seed("");
    println!("Seed generated: {} bytes\n", seed.len());

    // Create master extended private key
    let secp = Secp256k1::new();
    let xpriv = match Xpriv::new_master(Network::Bitcoin, &seed) {
        Ok(x) => {
            println!("✓ Master key derived successfully\n");
            x
        },
        Err(e) => {
            println!("✗ Failed to derive master key: {:?}", e);
            return;
        }
    };

    // Get the fingerprint
    let fingerprint = xpriv.fingerprint(&secp);

    println!("┌─────────────────────────────────────┐");
    println!("│  Master Key Fingerprint: {:8x}  │", fingerprint);
    println!("└─────────────────────────────────────┘\n");

    println!("This is the fingerprint you should use in the app");
    println!("to verify the correct word order.\n");

    // Show master key info (without revealing private key)
    println!("Additional Information:");
    println!("- Network: Bitcoin Mainnet");
    println!("- Derivation: m (master key)");
    println!("- Fingerprint format: 8 hexadecimal characters");
}
