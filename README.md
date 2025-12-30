# Alloy Demo

A compiled Rust project demonstrating how to use the [Alloy](https://github.com/alloy-rs/alloy) crate to interact with the Ethereum blockchain.

## Features

- **Connect to Ethereum**: Connects to the Ethereum Mainnet using a public RPC endpoint.
- **Block Info**: Fetches the current block number.
- **Account Balance**: Retreives the Ether balance of a specific address (e.g., Vitalik Buterin).
- **ERC-20 Interaction**: Uses the `sol!` macro to interact with the USDC smart contract and fetch token balances.
- **ENS Resolution**: Includes logic for resolving ENS names (like `vitalik.eth`).
    - *Note: Currently falls back to a hardcoded address due to API specificities in the latest Alloy version.*

## Prerequisites

- **Rust**: Ensure you have a recent version of Rust installed (Edition 2021+).
    - If needed, update via: `rustup update`

## Usage

1.  **Clone the repository** (if applicable) or navigate to the project directory.

2.  **Run the application**:
    ```bash
    cargo run
    ```

3.  **Expected Output**:
    You should see output similar to:
    ```text
    🔹 Current Block Number: 24125831
    Naming resolving fallback: 0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045
    🔹 Vitalik's Balance (in Wei): 23692926521401479928
    🔹 Vitalik's Balance (in ETH): 23.692926521401479928
    🔹 USDC Balance: 4130787928 USDC
    ```

## Code Structure

- `src/main.rs`: Contains all the logic for the provider setup, block fetching, balance queries, and contract interaction.
- `Cargo.toml`: Manages dependencies, primarily `alloy`, `tokio`, and `eyre`.

## Troubleshooting

- **Compilation Errors**: If you encounter errors related to `serde` or `alloy-ens`, ensure you are using the versions specified in `Cargo.toml`. The project serves as a working example for Alloy `1.2.1`.
