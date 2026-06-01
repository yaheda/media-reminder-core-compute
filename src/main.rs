mod models;

use base64::{engine::general_purpose::STANDARD, Engine};
use models::GeminiResponse;
use std::env;

const PROMPT: &str = r#"Analyze this screenshot. Extract any media the person intends to watch or read.
Respond with strict JSON matching this schema:
{ "found": boolean, "title": string | null, "media_type": "movie" | "tv_show" | "book" | "unknown" | null }
"found" must be true only if a clear media title is present."#;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image_path = env::args().nth(1).expect("usage: core-compute <image-path>");
    let project_id = env::var("GCP_PROJECT_ID").expect("GCP_PROJECT_ID not set");
    let access_token = env::var("VERTEX_ACCESS_TOKEN").expect("VERTEX_ACCESS_TOKEN not set");

    let image_bytes = tokio::fs::read(&image_path).await?;
    let encoded = STANDARD.encode(&image_bytes);

    let payload = serde_json::json!({
        "contents": [{
            "role": "user",
            "parts": [
                {
                    "inlineData": {
                        "mimeType": "image/jpeg",
                        "data": encoded
                    }
                },
                { "text": PROMPT }
            ]
        }],
        "generationConfig": {
            "responseMimeType": "application/json"
        }
    });

    let url = format!(
        "https://us-central1-aiplatform.googleapis.com/v1/projects/{}/locations/us-central1/publishers/google/models/gemini-2.5-flash:generateContent",
        project_id
    );

    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .bearer_auth(&access_token)
        .json(&payload)
        .send()
        .await?;

    let status = response.status();
    let body: serde_json::Value = response.json().await?;

    if !status.is_success() {
        eprintln!("Vertex AI error {}: {}", status, body);
        std::process::exit(1);
    }

    let text = body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("unexpected response shape")?;

    let result: GeminiResponse = serde_json::from_str(text)?;
    println!("{:#?}", result);

    Ok(())
}
