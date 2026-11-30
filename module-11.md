# 11 · Bonus: Unusual instruction formats and arithmetic

1971 examples: ZEBRA (chapter 12), UNIVAC Scientific 1103A (13), MIDAC (14), Strela (15), Pegasus (9) and an eight-bit-character computer (10). These examples motivated comparison of alternative instruction encodings.

## Why encode operands differently?

If an instruction names multiple memory operands, it can express more work directly but spends more bits on addresses and can require many memory transactions. An accumulator instruction implicitly reads and writes a register, saving encoding bits. Register-register instructions need only short register indices but require explicit memory transfers.

Suppose memory has 4096 locations. Each full memory address needs twelve bits. A three-address operation therefore needs 36 bits just for its operands. With sixteen registers, three register indices need only twelve bits.

## Laboratory: compare instruction traces

~~~python
memory = {"a": 7, "b": 5, "c": 2}
# Accumulator machine: LOAD a; ADD b; MUL c
acc = memory["a"]
acc += memory["b"]
acc *= memory["c"]

# Three-register machine: operands loaded explicitly.
r = [memory["a"], memory["b"], memory["c"], 0]
r[3] = r[0] + r[1]
r[3] *= r[2]
assert acc == r[3] == 24
~~~

These are abstract examples, not actual historical instruction encodings. To compare implementations, count instruction bytes, memory accesses, hardware registers and dependency chains. One's complement, sign-magnitude, decimal and two's complement arithmetic also impose different rules for overflow and signed zero. Two's complement permits a shared binary adder for signed and unsigned addition, with different interpretations of flags.

**When:** a compact accumulator core is attractive under tight area constraints. A large register file is helpful for compilers and instruction-level parallelism, but ports, bypass paths and register pressure still matter.

**Exam question:** Is an instruction with more operands always faster? No; decode, memory latency, clock period and total instructions determine execution time.

## Edition history and technological replacement

- **Removed:** the separate 1971 studies listed above are absent as standalone chapters in the 1982 contents.
- **Why:** the 1982 preface explicitly identifies the number of instruction addresses as a less useful classification axis following widespread adoption of general-register organizations. No separate removal explanation is given for each machine.
- **Replacement:** more recent general-register designs, including PDP-11 (1982 chapter 38) and Intel 8008–8086 (chapter 37, an evolutionary series rather than uniformly general-register machines). Later load/store RISC made a different encoding trade-off again.
- **What survives:** accumulator conventions, implicit operands, vector and memory operations, code-density constraints and instruction encoding trade-offs.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
