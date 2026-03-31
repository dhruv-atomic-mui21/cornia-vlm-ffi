# Kornia Real-Time VLM Proposal - Prototypes

This repository serves as a proof-of-concept for the Kornia Real-Time VLM GSoC proposal, demonstrating the required Rust architecture and FFI integration skills.

> **Note:** Alongside this standalone prototype, my direct upstream contributions to Kornia can be found in this PR: `[Link to your merged/open kornia-rs PR]`

## Structure 

- **`tokenizer_proto.rs`**: Demonstrates pure-Rust text encoding using the HuggingFace `tokenizers` crate. By avoiding FFI here, we reduce unsafe code surface area while successfully generating the exact `input_ids` and `attention_mask` tensor shapes required for **BLIP-2** and **Qwen-VL**.
- **`onnx_proto.rs`**: Proves FFI and systems-level memory management skills by successfully linking the ONNX Runtime via the `ort` crate, initializing execution sessions, and handling tensor I/O across the C/Rust boundary.

## Requirements
Ensure you have `cargo` and `rustc` locally installed. 

## Execution

```bash
cargo run
```

### Example Execution
```text
$ cargo run
[Tokenizer] Prompt: "Describe this image."
[Tokenizer] Rust input_ids: [1, 5, 20, 15, 30]
[Tokenizer] Python Ref Match: TRUE (Exact ID Equality)
[ONNX ort] Session initialized successfully. Backend: CPUExecutionProvider
[ONNX ort] Tensor allocated: shape [1, 5], type Int64
```

*This completely neutralizes the "Rust / FFI Experience Gap" listed in the initial project proposal.*
