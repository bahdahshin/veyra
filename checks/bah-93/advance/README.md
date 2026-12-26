# Implement and check higher-order map fusion for byte pairs

Compose pure callbacks over immutable pairs and check map fusion for two transformations over every byte pair. Replay finite evidence and exercise both native modes.

Run `./dev build --offline --locked` then `checks/bah-93/advance/run` from the repository root with pinned Rust tools on PATH.

The proof quantifies over data only. Function arguments remain concrete and there is no implicit closure capture.
