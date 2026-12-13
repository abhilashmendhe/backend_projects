pub mod parse_cli;
use alloy::eips::BlockNumberOrTag;
use clap::Parser;
use clap::ValueEnum;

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

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum GetBlockInfo {
    BLOCKINFO,
    BLOCKLOGS,
}

#[derive(Parser, Debug)]
pub struct ServerCli {
    #[arg(long)]
    pub rpc_url: String,

    #[arg(long, value_enum, default_value_t = GetBlockInfo::BLOCKINFO)]
    pub get_block_info: GetBlockInfo,

    #[arg(long, value_parser = parse_block_num_or_tag, default_value = "latest")]
    pub block_num_or_tag: BlockNumberOrTag,
}


fn parse_block_num_or_tag(s: &str) -> Result<BlockNumberOrTag, String> {
    // println!("I am custom parser for block number or tag");
    // println!("value passed: {}", s);
    if s.eq("latest") {
        return Ok(BlockNumberOrTag::Latest);
    };
    if let Ok(n) = s.parse::<u64>() {
        Ok(BlockNumberOrTag::Number(n))
    } else {
        Err(String::from("Unknown value passed! Not able to parse block number or tag"))
    }
}