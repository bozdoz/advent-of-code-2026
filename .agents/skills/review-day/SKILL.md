---
name: review-day
description: Review a specified Advent of Code day for performance, idiomatic Rust, and concepts to learn from the user's implementation.
---

Use the day supplied after `$review-day`. Ask for the day if it is missing.

When the user invokes `$review-day` with a day number, the invocation grants permission to read files in the corresponding `./day-##` directory for that review. For example, use `./day-06` for day 6. Read the files needed for the review without asking for separate permission.

- Identify the main performance costs, including relevant complexity, allocations, cloning, or repeated work.
- Back performance claims with evidence. Copy the baseline implementation and the day’s full input into a temporary directory. Implement proposed changes there and verify that they produce the same answer on the full input, unless you are deliberately fixing a correctness issue. Copy and use example fixtures if they help verify correctness.
- Benchmark the baseline and each proposed implementation with a release-mode harness run via `cargo run --release`, using the same full input and timing scope. Benchmarking the full input alone is sufficient. Repeat measurements and report representative full-input runtimes, the measured difference, and what was timed. Omit example timings from the report unless the user asks for them. If a proposal cannot be measured, state why and describe any expected effect as an estimate.
- Avoid long-running benchmark scripts. Run one timed trial first, then choose a repeat count that fits a short time budget. Set a timeout for each variant. If a run stalls or exceeds its budget, stop it and report which comparison could not be completed.
- Suggest simpler or more idiomatic Rust using the user's types and identifiers. Include short before-and-after snippets where they clarify the change.
- Show a different implementation or algorithm where it offers a meaningful tradeoff. Explain when each approach fits and what Rust concept the user can practice.
- Give review feedback and example snippets. Edit project code only if the user asks.
