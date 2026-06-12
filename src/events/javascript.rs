#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JsAnalysisDone {
    pub script_count: u32,
}