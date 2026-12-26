# Tests of tools/bibliography.py

`tests/bibliography.rs` builds a small sample repository in a temporary folder, runs
`python3 -I tools/bibliography.py --write`, changes one thing, and runs `--check`. Each case proves
one failure of the check, and the names of the function in the message.
