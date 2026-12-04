# Computer Structures: independent study guide

Original undergraduate study notes covering all 52 numbered chapters of *Computer Structures: Principles and Examples* (Daniel P. Siewiorek, C. Gordon Bell and Allen Newell, McGraw-Hill, 1982). This is an independent companion, not an official edition or a substitute for the historical papers. The repository license covers original material here, not the linked book, papers or diagrams.

## Read and study

Open the [GitHub Pages reader](https://reverse-distill-computer-textbooks.github.io/computer_structures_principles_and_examples/). The chapter index and sidebar use the same [catalog](book.json). The nine original topical modules and six historical bonuses comparing the 1971 and 1982 editions remain available in the reader, including existing `#01` through `#15` links.

| Route | What to compare |
| --- | --- |
| [PDP-8 layers](chapters/ch-08.md) → [AMD PDP-8 implementation](chapters/ch-15.md) | The same ISA through an architectural trace and a microcycle trace |
| [Am2901/2909](chapters/ch-13.md) → [Am2903/2910](chapters/ch-14.md) | Arithmetic width versus microaddress width; carry, shifting and sequencing |
| [System/360 contract](chapters/ch-40.md) → [family implementations](chapters/ch-41.md) | Separate programmer-visible effects from model-specific timing |
| [IBM Model 30](chapters/ch-12.md) → [Model 91](chapters/ch-18.md) → [Tomasulo](chapters/ch-19.md) | Reuse a narrow datapath versus overlap work and tag dependencies |
| [Early Intel](chapters/ch-37.md) | Source translation, binary compatibility and the bus/prefetch boundary |

Run the equivalent examples in [Python and Rust](labs/README.md). Both use only the standard library:

```sh
python3 -m unittest discover -s tests -v
python3 labs/architecture.py
cargo test --locked --manifest-path labs/rust/Cargo.toml
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

The examples are teaching models, not complete emulators or historical timing claims. For local reading, run `python3 -m http.server 8000` here and open [localhost:8000](http://localhost:8000/). Markdown rendering and syntax highlighting use pinned browser libraries; without them the reader shows plain text.

To publish another chapter, add its Markdown file and set its `path` in `book.json`. Start each note with an H1 and use H2s for its section outline. No parallel sidebar or chapter list needs editing.

Original textbook contents: [chapters 1–29](https://gordonbell.azurewebsites.net/computer_structures_principles_and_examples/contents.html) and [chapters 30–52](https://gordonbell.azurewebsites.net/computer_structures_principles_and_examples/csp0008.htm). Chapter labels in this companion are editorial; the source pages provide the original titles.
