use thiserror::Error;
#[derive(Debug, Error)]
pub enum ErrorMess {
    #[error("establish connect fail, {0}")]
    WsaError(i32),
}
