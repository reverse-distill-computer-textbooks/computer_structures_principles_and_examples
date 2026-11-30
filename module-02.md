# 02 · Build a small instruction-set machine

## Stored programs and instruction encoding

A stored-program computer represents instructions as memory words. Fetch reads the next instruction at the program counter (PC), decode identifies the operation and operands, execute changes state, and the PC selects the following instruction. Unlike a fixed-function calculator, software can select new sequences without rewiring the hardware.

**Why:** stored programs permit reusable general-purpose hardware. **When:** use general-purpose execution when workload flexibility is important; fixed datapaths may be superior for narrow repetitive workloads.

Instruction encoding balances opcode space, register fields and immediate range. Consider a fictional 8-bit word with a 2-bit opcode and 6-bit operand. Four opcodes are enough for a miniature accumulator machine; memory addresses are limited to 64 words. This illustrates trade-offs seen in early small computers without copying a historical instruction encoding.

```python
def run(memory, limit=100):
    mem = list(memory) + [0] * (64 - len(memory))
    pc = acc = 0
    for _ in range(limit):
        word = mem[pc]
        pc = (pc + 1) & 63
        op, arg = word >> 6, word & 63
        if op == 0:  # LOAD
            acc = mem[arg]
        elif op == 1:  # ADD
            acc = (acc + mem[arg]) & 255
        elif op == 2:  # STORE
            mem[arg] = acc
        else:  # HALT (operand ignored)
            return acc, mem
    raise RuntimeError("step limit")

a, m = run([4, 64+5, 128+6, 192, 7, 8, 0])
assert a == m[6] == 15
```

## Addressing and registers

An accumulator design minimizes register encoding but repeatedly moves values through one register. General-purpose registers keep intermediate values close to the ALU. Immediate operands avoid memory reads; indirect addressing makes pointers possible; indexed addressing simplifies arrays. Stack machines use implicit operands, often shortening encodings at the expense of stack traffic or difficult scheduling.

**When:** compact control programs may favor simple encodings; compiler-generated arithmetic commonly benefits from multiple registers. Addressing modes should be evaluated by code density, decode complexity, and memory references, not by counting modes.

## Compatibility and execution boundaries

An ISA specifies arithmetic width, flags, memory effects and exceptions. A simulator can serve as a reference for an RTL implementation. Compare architectural state after each retired instruction, not after each cycle, when implementations have different latency.

Historical connection: the PDP-8 used 12-bit words and an accumulator-centered architecture. The PDP-11 instead offered 16-bit words and a richer register/addressing organization. These differences reflect constraints and software needs, not an inevitable progression.

**Exam check:** Why mask addition with 255? Python integers do not overflow at eight bits; the model must enforce the machine's arithmetic width.
