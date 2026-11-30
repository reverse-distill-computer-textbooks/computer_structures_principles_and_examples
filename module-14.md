# 14 · Bonus: Hardware designed around languages

1971 examples: the complex-information command structure (chapter 30), FORTRAN machine (31), EULER implementation on System/360 Model 30 (32), and NOVA list-oriented computer (26; not the Data General Nova minicomputer).

## Why bring language operations closer to hardware?

A high-level language abstracts expressions, data structures, type rules and control flow. Implementing frequently used abstractions directly in hardware or microcode may reduce instruction count and interpreter dispatch. But tightly coupling hardware to one language makes changes in semantics or representation expensive and can be inefficient for other workloads.

A list-oriented machine illustrates the difference between operations on linked data and on contiguous numeric arrays. A pointer chain creates dependent memory requests; an array permits more predictable addresses and parallel access.

## Laboratory: an expression bytecode interpreter

~~~python
def execute(code):
    stack = []
    for op, arg in code:
        if op == "PUSH":
            stack.append(arg)
        elif op in ("ADD", "MUL"):
            b, a = stack.pop(), stack.pop()
            stack.append(a+b if op == "ADD" else a*b)
        else:
            raise ValueError(op)
    assert len(stack) == 1
    return stack[0]

assert execute([("PUSH", 2), ("PUSH", 3),
                ("ADD", None), ("PUSH", 4),
                ("MUL", None)]) == 20
~~~

The stack machine is a fictional VM, not an EULER or FORTRAN implementation. The same bytecode could be interpreted, compiled to native instructions or implemented by a hardware state machine.

**When:** hardware acceleration is appropriate when operations are common, stable, and expensive enough to justify specialization. A VM or compiler is generally preferable when language evolution, portability, and optimization flexibility dominate.

**Exam question:** Why might a compiler be faster than a direct bytecode implementation? It can optimize across bytecode boundaries, allocate registers and eliminate redundant operations.

## Edition history and technological replacement

- **Removed:** the individual 1971 papers above are absent as dedicated 1982 chapters.
- **Why:** no per-paper removal rationale is documented. Language-oriented computing itself was retained; newer implementations offered alternative design points.
- **Replacement:** the 1982 SYMBOL, HP 9845A and IBM System/38 studies (chapters 30–32) address related questions. Later optimizing compilers, virtual machines and JIT compilation became common alternatives to language-specific hardware.
- **What survives:** bytecode, stack machines, tagged representations, hardware-assisted bounds checking and domain-specific accelerators.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
