# Computer Structures labs: Python and Rust

The examples model small architecture contracts. They are not cycle-accurate emulators or reproductions of vendor microcode. Both versions use only the standard library. Run the commands below from the repository root with Python 3.10+ and stable Rust with Cargo.

| Experiment | What to change | What should stay true |
| --- | --- | --- |
| PDP-8 TAD | Use two carry-producing adds separated by a non-carry add | LINK toggles on each carry; a non-carry leaves it untouched |
| PDP-8 effective address | Put a current-page instruction at octal `0377` | The operand uses the fetched instruction's page, not the incremented PC |
| Sliced ALU | Change width and slice size together | Recombining the masked result and final carry agrees with full-width addition |
| Microsequencer | Nest a call inside a subroutine | The inner return resumes the outer subroutine before the original caller |
| Memory banks | Compare unit stride and stride equal to bank count | Independent banks increase request rate; no bank has become faster |
| Tomasulo tags | Finish the younger write first | The old result reaches listeners without overwriting the newer register value |
| 8086 address | Compare two different segment:offset pairs that alias | The computed address is a 20-bit physical byte address |
| System/360 RX | Give R0 a nonzero value and encode zero for both address fields | Encoding zero contributes zero, regardless of R0 |

```sh
python3 labs/architecture.py
python3 -m unittest discover -s tests -v
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

The parity check compares the two sample programs' output. The per-language unit suites also exercise edge cases that are not printed by the demos. Try changing one bug at a time, such as assigning LINK from carry rather than XORing it, then predict which tests should fail.

Start from [the Python model](./architecture.py) or [the Rust model](./rust/src/main.rs).
