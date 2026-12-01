pub mod parse_cli;
use alloy::eips::BlockNumberOrTag;
use clap::Parser;

// #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
#[derive(Debug, PartialEq)]
pub enum RpcType {
    WSS,
    HTTP,
}

// #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
#[derive(Debug, PartialEq)]
pub enum BlockChainNetwork {
    TESTNET,
    MAINNET,
    LOCALNET,
}

#[derive(Parser, Debug)]
pub struct ServerCli {
    #[arg(long)]
    pub rpc_url: String,

    #[arg(long, default_value = "latest")]
    pub block_num_or_tag: BlockNumberOrTag,
}
