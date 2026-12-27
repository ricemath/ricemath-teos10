Inspect the five listed lint files against the pinned base.
Fix remaining sites without changing signatures or arithmetic order.
Run focused Go, JavaScript, TypeScript and Rust lint checks; leave the full gate to the factory.
The base TypeScript check passes, but listed ABI/type sites remain; six Go sites remain. The baseline already contains only src/lib.rs, so no matching counts can be lowered.
Fixed six Go sites and added explicit WebAssembly ABI and option types; no arithmetic or public declaration changed. Running focused validation next.
