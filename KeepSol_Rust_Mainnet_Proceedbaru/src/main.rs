use tokio;
use dotenv::dotenv;
use std::env;
use log::{info, error};

#[tokio::main]
async fn main() {
    dotenv().ok();
    env_logger::init();

    let solana_rpc_url = env::var("SOLANA_RPC_URL").unwrap_or("https://api.mainnet-beta.solana.com".to_string());
    info!("Connecting to Solana RPC at: {}", solana_rpc_url);

    // Example placeholder logic
    match solana_client::rpc_client::RpcClient::new(solana_rpc_url.clone()).get_slot() {
        Ok(slot) => info!("Current Solana slot: {}", slot),
        Err(err) => error!("Error fetching slot: {:?}", err),
    }
}