use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Movie,
    TvShow,
    Book,
    Unknown,
}

#[derive(Debug, Deserialize)]
pub struct GeminiResponse {
    pub found: bool,
    pub title: Option<String>,
    pub media_type: Option<MediaType>,
}
