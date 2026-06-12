#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PageCrawled {
    pub url: String,
    pub status: u16,
}