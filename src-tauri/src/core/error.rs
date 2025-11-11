use thiserror::Error;

#[derive(Error, Debug)]
pub enum VisheraError {
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Sing-box not found")]
    SingBoxNotFound,

    #[error("Invalid config: {0}")]
    InvalidConfig(String),

    #[error("Vishera is already running")]
    AlreadyRunning,

    #[error("Vishera is not running")]
    NotRunning,

    #[error("Process error: {0}")]
    ProcessError(String),

    #[error("URL parse error: {0}")]
    UrlError(#[from] url::ParseError),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("DNS error: {0}")]
    DnsError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Subscription expired")]
    SubscriptionExpired,

    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Cryptographic error: {0}")]
    CryptoError(String),
    
    #[error("Resource busy: {0}")]
    ResourceBusy(String),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Other error: {0}")]
    Other(String),
}

// Удаляем конфликтующую имплементацию From<std::io::Error>
// так как уже есть #[from] std::io::Error для IoError