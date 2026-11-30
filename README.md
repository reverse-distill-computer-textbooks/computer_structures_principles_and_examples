# Computer Structures — independent study guide

Original university-level computer architecture study modules, inspired by historical computing and the subject matter of *Computer Structures: Principles and Examples*, Daniel P. Siewiorek, C. Gordon Bell and Allen Newell, McGraw-Hill, 1982, ISBN 9780070573024. [Author's publication site](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm).

This is an independent companion, not an official edition or a chapter-by-chapter reconstruction. The source book remains copyrighted. The examples and diagrams are newly authored; the existing repository license applies to original repository content, not third-party publications.

## Read

Open [index.html](index.html) via GitHub Pages, or read the Markdown files directly on GitHub. For local use, run `python3 -m http.server 8000` from the repository root and visit http://localhost:8000/. An HTTP server is required for fetching Markdown. The reader uses pinned CDN libraries and needs network access to them.

## Study modules

- [01 · Thinking in layers](module-01.md)
- [02 · Build a small instruction-set machine](module-02.md)
- [03 · Datapaths and microprogrammed control](module-03.md)
- [04 · Memory, addressing and protection](module-04.md)
- [05 · I/O and asynchronous events](module-05.md)
- [06 · Pipelining and parallel arithmetic](module-06.md)
- [07 · Multiprocessors and communication](module-07.md)
- [08 · Computer networks and reliable systems](module-08.md)
- [09 · Architecture case-study laboratory](module-09.md)

## Bonus historical chapters (1971 → 1982)

- [10 · Bonus: Rotating memory and timing-aware code](module-10.md)
- [11 · Bonus: Unusual instruction formats and arithmetic](module-11.md)
- [12 · Bonus: Decimal business machines and desktop calculators](module-12.md)
- [13 · Bonus: Dedicated controllers, displays and real-time I/O](module-13.md)
- [14 · Bonus: Hardware designed around languages](module-14.md)
- [15 · Bonus: Early computer families and distributed systems](module-15.md)

The edition comparison uses the 1971 and 1982 tables of contents and the 1982 preface. Absence of a standalone case study is distinguished from removal of an entire concept. Individual editorial motivations are identified as interpretations unless documented.

## Study method

Read the design problem, explain the alternative, identify the trade-off, execute the Python 3 examples, then answer the exam checks without looking. SystemVerilog snippets illustrate RTL and require a simulator/testbench for dynamic testing.

## Publishing

In repository Settings → Pages, choose Deploy from a branch, main, /(root), if available. The repository is public. Pages must be enabled in the repository settings before the site is served. Expected project URL once enabled: https://reverse-distill-computer-textbooks.github.io/computer_structures_principles_and_examples/

To add a module, create its Markdown file and add its path/title to the manifest in index.html. Diagrams use paths relative to the repository root.

## Further reading

- [Gordon Bell's publications](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm)
- [Computer History Museum collection](https://www.computerhistory.org/collections/)
- [Bitsavers historical manuals](https://bitsavers.org/)
