mod tokenizer_proto;
mod onnx_proto;

use anyhow::Result;
use std::fs;
use std::path::Path;

fn setup_dummy_files() -> Result<()> {
    let dummy_tokenizer = r#"{
      "version": "1.0",
      "truncation": null,
      "padding": null,
      "added_tokens": [],
      "normalizer": null,
      "pre_tokenizer": {
        "type": "Whitespace"
      },
      "post_processor": null,
      "decoder": null,
      "model": {
        "type": "WordPiece",
        "unk_token": "[UNK]",
        "continuing_subword_prefix": "##",
        "max_input_chars_per_word": 100,
        "vocab": {
          "[UNK]": 0,
          "Describe": 1,
          "this": 5,
          "image": 20,
          ".": 30
        }
      }
    }"#;
    
    if !Path::new("tokenizer.json").exists() {
        fs::write("tokenizer.json", dummy_tokenizer)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    // Ensure assets exist
    setup_dummy_files()?;

    let _ = tokenizer_proto::run_tokenizer_prototype(
        "tokenizer.json", 
        "Describe this image."
    );

    let _ = onnx_proto::run_onnx_prototype("blip2_vlm.onnx");

    Ok(())
}
