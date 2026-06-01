  export GCP_PROJECT_ID=<your-project>
  export VERTEX_ACCESS_TOKEN=$(gcloud auth print-access-token)
  cd core-compute
  cargo run -- /path/to/screenshot.jpg
  
cargo run -- test-assets/screen1.png

