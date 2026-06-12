#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DnsResolved {
    pub domain: String,
    pub ip: String,
}