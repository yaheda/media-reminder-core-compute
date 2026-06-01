# Media Reminder Hub

Turns social media screenshots into scheduled reminders. Share a screenshot of a movie, show, or book mention → the system extracts the title using Gemini → reminds you 7 days later via Cloud Tasks.

## Architecture

```
Flutter app  →  Rust (Cloud Run)  →  Vertex AI (Gemini 2.5 Flash)
                      ↓                        ↓
                 Cloud Tasks              Firestore
               (7-day reminder)        (media record)
```

## core-compute

The Rust backend. Currently a CLI extraction tester; will become the Cloud Run HTTP handler.

**What it does:**
1. Reads a local image file
2. Sends it to Gemini 2.5 Flash via Vertex AI with a strict JSON schema prompt
3. Parses and prints the extracted media entity (`title`, `media_type`, `found`)

### Prerequisites

- Rust toolchain (`rustup`)
- A GCP project with Vertex AI API enabled
- `gcloud` CLI authenticated

### Setup

```bash
export GCP_PROJECT_ID=your-project-id
export VERTEX_ACCESS_TOKEN=$(gcloud auth print-access-token)
```

### Run

```bash
cd core-compute
cargo run -- test-assets/screen1.png
```

**Example output:**
```
GeminiResponse {
    found: true,
    title: Some("Severance"),
    media_type: Some(TvShow),
}
```

### Project structure

```
core-compute/
├── Cargo.toml
├── src/
│   ├── main.rs       # entrypoint, Vertex AI call
│   └── models.rs     # MediaType enum, GeminiResponse struct
└── test-assets/      # local screenshots for testing
```

## Extracted schema

```json
{
  "found": true,
  "title": "string or null",
  "media_type": "movie | tv_show | book | unknown | null"
}
```

## Credentials

No hardcoded credentials. All GCP access uses short-lived tokens from `gcloud auth print-access-token` locally, and Workload Identity / IAM role bindings on Cloud Run.
