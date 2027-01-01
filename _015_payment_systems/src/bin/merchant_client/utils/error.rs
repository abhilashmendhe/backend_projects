use thiserror::Error;

#[derive(Debug, Error)]
pub enum MerchantClientErr {
    #[error("{}", 0)]
    IOErr(#[from] std::io::Error),

    #[error("{}", 0)]
    VarErr(#[from] std::env::VarError),
}
