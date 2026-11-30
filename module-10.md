# 10 · Bonus: Rotating memory and timing-aware code

1971 case studies: LGP-30/LGP-21 (chapter 16), IBM 650 (chapter 17), and related serial-memory machines such as Pilot ACE (chapter 11).

## Why rotational or serial storage changes the ISA

A drum presents locations in a repeating order as its surface rotates. A delay line circulates data through a propagation medium. A processor cannot necessarily retrieve an arbitrary word at the next clock. The physical position or phase of an instruction determines when it is available.

An instruction containing an explicit successor address allows the programmer to place the next instruction near the position that will arrive just after the current operation. This is a different design pressure from conventional sequential PC increment. The IBM 650, a decimal drum computer, made instruction placement an important optimization problem; the LGP machines illustrate inexpensive serial architectures.

**When:** this strategy matters when rotational wait dominates compute time. For SRAM-based instruction memory, an explicit next-address field is usually wasted encoding space. Modern memory controllers still schedule requests according to physical timing, but programmers rarely encode individual instruction locations to match a rotating primary memory.

## Laboratory: optimum placement

The following is a fictional rotating store, not an emulator of any listed machine. Each position passes the read head in one tick; an operation occupies three ticks after its fetch.

~~~python
def access_time(start, positions, period=16, execute=3):
    time = start
    for address in positions:
        time += (address - time) % period
        time += execute
    return time - start

assert access_time(0, [0, 3, 6]) == 9
assert access_time(0, [0, 1, 2]) == 37
~~~

The sequential layout misses the next slot twice, waiting fourteen ticks each time. The spaced layout avoids those waits. A real optimizer must consider instruction-dependent timing, branch targets, data fetches and hardware-specific interleaving.

**Exam question:** Why does increasing ALU speed sometimes worsen a carefully optimized instruction placement? It can change the arrival phase and invalidate the planned schedule.

## Edition history and technological replacement

- **Removed:** the dedicated 1971 chapter treatments of LGP-30/LGP-21, IBM 650 and Pilot ACE do not appear as standalone chapters in the 1982 contents.
- **Why:** the 1982 preface documents a shift toward design dimensions with greater contemporary performance impact and notes convergence in instruction-set design. It does not specify a machine-by-machine reason. Declining importance of cyclic primary memory is an engineering interpretation.
- **Replacement:** magnetic-core random access, then semiconductor RAM, followed by caches and memory hierarchies. Compare 1982 chapters 10 (Atlas storage) and 37 (Intel microprocessors). These are thematic successors, not a documented one-to-one replacement.
- **What survives:** physical placement optimization, memory-bank timing, DRAM row locality and deterministic scheduling in some accelerator designs.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
