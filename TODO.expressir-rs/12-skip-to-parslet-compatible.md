**Status: CLOSED 2026-12-10 — measured on parsanol 1.7.3, the gate fails**

Re-measured with `examples/normalize_bench` on the 3MB corpus
(`mim_concatenated.exp`, 3 rounds, release): normalize 0.86-0.93s vs
raw parse 9.5-10.0s = **8-9% of parse+normalize**. The engine bump
(rs#203) diluted the share — it was 12-14% on the 1.5.x engine. As a
share of the cold pipeline (`parse_to_model_hash` 10.5s) it is ~8.5%;
of the full from_file lane (23.4s) **~3.8%** — below the >=8%
end-to-end gate this file sets, and the cost is a second walk layer
(walk.rs + model_json/*, ~485 lines) maintained forever with its own
parity surface. Not worth it. Re-open only if parsanol stabilizes a
raw-tree contract (route 1) that would force the port anyway.

## Why

`to_parslet_compatible` normalization is a steady 12-14% of the parse
pipeline (normalize_bench). The core path does not need parslet
shapes; only the walk layer (hash_get/children_of in expressir-rs
model_json) consumes them.

## Two routes

1. **Preferred — parsanol raw-tree API** (TODO.expressir-rs/11.4):
   document/stabilize the tagged arena tree (`:sequence`/`:repetition`
   shape); port `walk.rs` + `model_json/*` to it; delete the
   normalization call from `ParsedTree::parse`.
2. **Without upstream**: keep a raw-tree branch of the walk layer in
   expressir-rs (`model_json_raw`) behind a cargo feature, fed by
   `parser.parse()` without normalize; parity-gate against the
   normalized path over the full corpus.

## Gates

- Wire parity: corpus + SRL to_hash byte-identical (both routes).
- Speedup ≥ 8% end-to-end cold compile, else not worth the second
  walker.

## Notes

The arena keys stay verbatim grammar atom names (tOPTIONAL vs Ruby's
snake_case `:t_optional`) — the raw walker must keep that mapping
table; it exists implicitly in walk.rs today.
