# 09 · Architecture case-study laboratory

## Compare machines by constraints, not nostalgia

Use a common comparison rubric: workload, technology, programmer interface, implementation resources, I/O, performance and limitations. Historical machines were not designed with today's transistor budgets. Their decisions are useful when translated into constraints rather than copied literally.

| Machine | Study question |
| --- | --- |
| Manchester Mark 1 | Why was electronic stored-program execution transformative? |
| PDP-8 | How do small word width and simple instruction encoding affect software? |
| Burroughs B5000 | How can a stack-oriented architecture support high-level languages? |
| Atlas | Why decouple programmer-visible storage from physical placement? |
| IBM System/360 | Why define a compatible architecture across different implementations? |
| AMD Am2900 | How can reusable slices construct processors of different widths? |
| PDP-11 | What does a richer register and addressing model offer? |
| ILLIAC IV | When does array parallelism pay off? |
| C.mmp | What happens when independently executing processors share resources? |

These are independent research prompts, not historical specification tables. Consult original manuals for exact encodings and timings.

## Compatibility experiment

Design two implementations of a fictional ADD operation. One uses a wide addition, the other adds individual bits. Exhaustively check all input combinations for a four-bit word.

```python
def fast(a,b):
    return (a+b)&15

def ripple(a,b):
    q=c=0
    for i in range(4):
        x,y=(a>>i)&1,(b>>i)&1
        q |= (x^y^c)<<i
        c = (x&y)|(x&c)|(y&c)
    return q

for a in range(16):
    for b in range(16):
        assert fast(a,b)==ripple(a,b)
```

**Why:** compatible implementations need not have the same internal organization. **When:** reference-model comparison is useful for bounded input spaces or sampled traces; exhaustive testing of a small operation is not a proof of a full CPU.

## Capstone

Extend the miniature machine from module 2 with a conditional branch, then implement its control as a state machine. Specify its encoding, program counter behavior and invalid instructions. Build a reference simulator, add tests for arithmetic wraparound and both branch outcomes, and compare retired state against an RTL design. Introduce a variable-latency memory interface and test that stalls never duplicate a store.

**Exam check:** What must remain unchanged if a compatible CPU replaces hardwired control with microcode? Architectural effects, exceptions and all other promised interface behavior. Cycle timing is preserved only when part of the contract.
