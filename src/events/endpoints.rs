#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EndpointDiscovered {
    pub url: String,
}