// src/bin/wallet_app.rs

// This file contains the main entry point for the command-line wallet application.
// It will handle parsing command-line arguments and dispatching to the appropriate wallet functions.

use clap::{Arg, Command, Subcommand};

use triangle_blockchain::wallet::{Wallet, Address, TransactionBuilder, UtxoManager, WalletDb};
use triangle_blockchain::crypto::errors::CryptoError;
use triangle_blockchain::network::NetworkClient; // Assuming a network client for broadcasting

#[derive(Subcommand, Debug)]
enum Commands {
    /// Creates a new wallet
    Create {
        /// Password to encrypt the wallet
        #[arg(short, long)]
        password: String,

        /// Path to save the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        path: String,
    },
    /// Sends Triangle tokens
    Send {
        /// Path to the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        wallet: String,

        /// Password to decrypt the wallet
        #[arg(short, long)]
        password: String,

        /// Recipient address
        #[arg(short, long)]
        to: String,

        /// ID of the triangle to send
        #[arg(long)]
        triangle_id: String,

        /// Operation to perform (subdivide, merge, transfer)
        #[arg(short, long)]
        operation: Option<String>,

        /// Parameters for the operation
        #[arg(long)]
        params: Option<String>,

        /// Transaction fee
        #[arg(short, long, default_value_t = 0.0)]
        fee: f64,
    },
    /// Checks the wallet balance
    Balance {
        /// Path to the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        wallet: String,

        /// Password to decrypt the wallet
        #[arg(short, long)]
        password: String,
    },
    /// Displays a receiving address
    Receive {
        /// Path to the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        wallet: String,

        /// Password to decrypt the wallet
        #[arg(short, long)]
        password: String,
    },


    /// Lists owned triangles
    Triangles {
        /// Path to the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        wallet: String,

        /// Password to decrypt the wallet
        #[arg(short, long)]
        password: String,
    },
    /// Displays transaction history
    History {
        /// Path to the wallet file
        #[arg(short, long, default_value = "wallet.dat")]
        wallet: String,

        /// Password to decrypt the wallet
        #[arg(short, long)]
        password: String,
    },
}

fn handle_create_command(wallet_path: &str, password: &str) {
    println!("Creating wallet at {} with password...", wallet_path);
    match Wallet::create(wallet_path, password) {
        Ok(_) => println!("Wallet created successfully!"),
        Err(e) => {
            eprintln!("Error creating wallet: {:?}", e);
            // TODO: More specific error handling based on CryptoError or other potential errors
        }
    }
}

fn handle_balance_command(wallet_path: &str, password: &str) {
    println!("Checking balance for wallet {}", wallet_path);
    match Wallet::load(wallet_path, password) {
        Ok(wallet) => {
            println!("Balance: {}", wallet.get_balance()); // Assuming Wallet has a get_balance method
        }
        Err(e) => eprintln!("Error loading wallet: {:?}", e), // TODO: More specific error handling
    }
}

fn handle_receive_command(wallet_path: &str, password: &str) {
    println!("Getting receive address for wallet {}", wallet_path);
    match Wallet::load(wallet_path, password) {
        Ok(mut wallet) => { // Wallet::load should return a mutable wallet to potentially generate new addresses
            // Assuming Wallet has a method like `get_or_create_receiving_address` that returns an Address
            match wallet.get_or_create_receiving_address() {
                Ok(address) => {
                    println!("Receiving address: {}", address.to_string());
                }
                Err(e) => eprintln!("Error getting receiving address: {:?}", e),
            }
        }

        Err(e) => eprintln!("Error loading wallet: {:?}", e), // TODO: More specific error handling
    }
}

fn handle_send_command(wallet_path: &str, password: &str, to_address: &str, triangle_id: &str, operation: Option<&String>, params: Option<&String>, fee: f64) {
    println!("Preparing to send triangle {} from wallet {} to {} with fee {}", triangle_id, wallet_path, to_address, fee);

    match Wallet::load(wallet_path, password) {
        Ok(wallet) => {
            println!("Wallet loaded successfully.");

            // Assuming TransactionBuilder has a `new` method and a `build_and_sign` method
            let mut tx_builder = TransactionBuilder::new();

            // Prepare transaction details
            let recipient_address = match Address::from_string(to_address) {
                Ok(addr) => addr,
                Err(e) => {
                    eprintln!("Error parsing recipient address: {:?}", e);
                    return; // Exit the function
                }
            };
            // TODO: Get UTXOs for the sender from the wallet or a UTXO manager
            let utxos = vec![]; // Placeholder for actual UTXOs

            match tx_builder.build_and_sign(&wallet, utxos, recipient_address, triangle_id.to_string(), operation.cloned(), params.cloned(), fee) {
                Ok(signed_transaction) => {
                    println!("Transaction built and signed successfully.");
                    // TODO: Initialize NetworkClient with appropriate network configuration
                    let network_client = NetworkClient::new(); // Placeholder
                    match network_client.broadcast_transaction(&signed_transaction) {
                        Ok(_) => println!("Transaction broadcast successfully!"),
                        Err(e) => eprintln!("Error broadcasting transaction: {:?}", e),
                    }


                }
                Err(e) => eprintln!("Error building or signing transaction: {:?}", e), // TODO: More specific error handling
            }
        }
        Err(e) => eprintln!("Error loading wallet: {:?}", e), // TODO: More specific error handling
    }
}


fn handle_history_command(wallet_path: &str, password: &str) {
    println!("Fetching history for wallet {}", wallet_path);
    // TODO: Implement history fetching logic using the wallet and potentially a network service
    match Wallet::load(wallet_path, password) {
        Ok(wallet) => {
            println!("Wallet loaded successfully. History fetching not yet implemented.");
            // Assuming Wallet has a method like `get_transaction_history`
            let history = wallet.get_transaction_history();
            if history.is_empty() {
                println!("No transaction history found for this wallet.");
            } else {
                println!("Transaction History: {:?}", history); // TODO: Format history output nicely
            }
        }
        Err(e) => eprintln!("Error loading wallet: {:?}", e), // TODO: More specific error handling
    }
}







fn main() {
    let cli = Command::new("triangle-wallet")
        .about("A command-line wallet for Triangle blockchain")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(Commands::all())
        .get_matches();

    match cli.subcommand() {
        Some(("create", sub_matches)) => {
            let password = sub_matches.get_one::<String>("password").unwrap();
            let path = sub_matches.get_one::<String>("path").unwrap();
            handle_create_command(path, password);
        }
        Some(("send", sub_matches)) => {
            let wallet_path = sub_matches.get_one::<String>("wallet").unwrap();
            let password = sub_matches.get_one::<String>("password").unwrap();
            let to_address = sub_matches.get_one::<String>("to").unwrap();
            let triangle_id = sub_matches.get_one::<String>("triangle_id").expect("triangle_id is required");
            let operation = sub_matches.get_one::<String>("operation");
            let params = sub_matches.get_one::<String>("params");
            let fee = sub_matches.get_one::<f64>("fee").unwrap();
            handle_send_command(wallet_path, password, to_address, triangle_id, operation, params, *fee);
            // Placeholder for send logic
        }
        Some(("balance", sub_matches)) => {
            let wallet_path = sub_matches.get_one::<String>("wallet").unwrap();
            let password = sub_matches.get_one::<String>("password").unwrap();
            handle_balance_command(wallet_path, password);
            // Placeholder for balance check logic
        }
        Some(("receive", sub_matches)) => {
            let wallet_path = sub_matches.get_one::<String>("wallet").unwrap();
            let password = sub_matches.get_one::<String>("password").unwrap();
            handle_receive_command(wallet_path, password);
        }
        Some(("triangles", sub_matches)) => {
            let wallet_path = sub_matches.get_one::<String>("wallet").unwrap();
            let password = sub_matches.get_one::<String>("password").unwrap();
            println!("Listing triangles for wallet {}", wallet_path);
            // Placeholder for list triangles logic
        }
        Some(("history", sub_matches)) => {
            let wallet_path = sub_matches.get_one::<String>("wallet").unwrap();
            let password = sub_matches.get_one::<String>("password").unwrap();
            handle_history_command(wallet_path, password);
        }
        _ => unreachable!(), // Should not happen due to subcommand_required(true) and arg_required_else_help(true)
    }

}