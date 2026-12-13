use alloy::eips::BlockNumberOrTag;
use clap::Parser;

use crate::utils::{
    error::TokenIndexerErr,
    parse_cli::{BlockChainNetwork, GetBlockInfo, RpcType, ServerCli},
};

pub fn parse_cli() -> Result<
    (
        String,
        RpcType,
        BlockChainNetwork,
        BlockNumberOrTag,
        GetBlockInfo,
    ),
    TokenIndexerErr,
> {
    // 1. Read available keys
    let _ = dotenv::dotenv().ok();
    let alch_api_key = std::env::var("ALCHEMY_RPC_API_KEY")?;
    let ankr_api_key = std::env::var("ANKR_RPC_API_KEY")?;
    let infura_api_key = std::env::var("INFURA_RPC_API_KEY")?;

    // 2. Parse
    let scli = ServerCli::parse();
    let mut rpc_url = scli.rpc_url;
    let get_block_info = scli.get_block_info;
    let block_num_or_tag = scli.block_num_or_tag;
    
    let api_key = if rpc_url.contains("ankr") {
        ankr_api_key
    } else if rpc_url.contains("alchemy") {
        alch_api_key
    } else if rpc_url.contains("infura") {
        infura_api_key
    } else {
        "".to_string()
    };
    rpc_url.push('/');
    rpc_url.push_str(&api_key);

    

    let rpc_type = if rpc_url.starts_with("http") {
        RpcType::HTTP
    } else {
        RpcType::WSS
    };

    let blockchain_network = if rpc_url.contains("127.0.0.1")
        || rpc_url.contains("localhost")
        || rpc_url.contains("0.0.0.0")
    {
        // Local Net
        BlockChainNetwork::LOCALNET
    } else if rpc_url.contains("sepolia") {
        // Test Net
        BlockChainNetwork::TESTNET
    } else {
        // Main Net
        BlockChainNetwork::MAINNET
    };

    Ok((
        rpc_url,
        rpc_type,
        blockchain_network,
        block_num_or_tag,
        get_block_info,
    ))
}
