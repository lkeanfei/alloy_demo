use alloy::providers::{Provider, ProviderBuilder};
use alloy::primitives::{address, Address};

use alloy::sol;
use eyre::Result;

// 1. Generate the Rust interface for a standard ERC-20 token
sol! {
    #[sol(rpc)] // This attribute generates the specific methods to call the contract
    interface IERC20 {
        function balanceOf(address account) external view returns (uint256);
        function decimals() external view returns (uint8);
        function symbol() external view returns (string memory);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Define the RPC Endpoint (Using a public node for this demo)
    // In production, use your Alchemy/Infura/Quicknode URL.
    let rpc_url = "https://eth.merkle.io".parse()?;

    // 2. Build the Provider
    // The "Provider" is your main interface to the blockchain.
    let provider = ProviderBuilder::new().disable_recommended_fillers().connect_http(rpc_url);

    // 3. Task A: Get the latest block number
    let block_number = provider.get_block_number().await?;
    println!("🔹 Current Block Number: {block_number}");

    // 4. Task B: Get the balance of an address (Resolution via ENS)
    // 4. Task B: Get the balance of an address (Resolution via ENS - Fallback to hardcoded)
    let vitalik_addr: Address = address!("d8dA6BF26964aF9D7eEd9e03E53415D37aA96045");
    println!("Naming resolving fallback: {vitalik_addr}");
    
    let balance = provider.get_balance(vitalik_addr).await?;
    
    // Format the balance from Wei (18 decimals) to Ether
    // Alloy has built-in formatting tools, but for simplicity here's the raw print:
    println!("🔹 Vitalik's Balance (in Wei): {balance}");
    
    // To format it nicely as ETH:
    use alloy::primitives::utils::format_ether;
    println!("🔹 Vitalik's Balance (in ETH): {}", format_ether(balance));

    // 5. Task C: Get ERC-20 Token Balance (USDC)
    // USDC Address on Ethereum Mainnet
    let usdc_addr = address!("A0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");

    // Create a contract instance
    let usdc = IERC20::new(usdc_addr, provider.clone());

    // Call the contract (read-only)
    let balance_data = usdc.balanceOf(vitalik_addr).call().await?;
    let _decimals = usdc.decimals().call().await?; 
    let symbol = usdc.symbol().call().await?;

    println!("🔹 USDC Balance: {} {}", balance_data, symbol);


    Ok(())
}
