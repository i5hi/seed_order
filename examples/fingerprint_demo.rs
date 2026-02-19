use bip39::Mnemonic;
use bitcoin::bip32::Xpriv;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;

fn main() {
    // Example: Generate a mnemonic and show its fingerprint
    let mnemonic_str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

    println!("Demo: Bitcoin Mnemonic Fingerprint");
    println!("==================================\n");

    println!("Mnemonic:");
    println!("{}\n", mnemonic_str);

    // Parse the mnemonic
    let mnemonic = Mnemonic::parse(mnemonic_str).expect("Valid mnemonic");

    // Generate seed (with no passphrase)
    let seed = mnemonic.to_seed("");

    // Create master extended private key
    let secp = Secp256k1::new();
    let xpriv = Xpriv::new_master(Network::Bitcoin, &seed).expect("Valid xpriv");

    // Get the fingerprint
    let fingerprint = xpriv.fingerprint(&secp);

    println!("Master Key Fingerprint: {:x}", fingerprint);
    println!("\nThis fingerprint is what you would enter in the app");
    println!("to find the correct order of scrambled mnemonic words.\n");

    // Demonstrate with scrambled words
    println!("Example scrambled words (same mnemonic, different order):");
    println!("about abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon");
    println!("\nThe app would try all permutations until it finds the order");
    println!("that produces fingerprint: {:x}", fingerprint);
}
