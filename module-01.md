# 01 · Thinking in layers

A computer is a collection of stateful components linked by communication paths. The same machine can be described at several levels: a Boolean circuit, a register-transfer machine, an instruction-set machine, or a system executing applications. These descriptions answer different questions and must agree at their interfaces.

## Contracts and state

**Why:** reasoning about billions of transistors is impractical when debugging a program. An abstraction specifies what matters while hiding implementation details. The instruction set architecture (ISA) specifies programmer-visible state and instruction effects; microarchitecture chooses the actual datapath and control. **When:** use an ISA model for compiler correctness, an RTL model for cycle and resource constraints, and gate-level models for timing and physical implementation.

A transition function maps present state and input to next state and output. For a synchronous circuit, updates occur at a clock edge. Software models often perform updates sequentially, so explicitly snapshot the old state when modeling simultaneous transfers.

![Abstraction layers](images/layers.svg)

```python
def tick(a, b, swap):
    return (b, a) if swap else (a, b)

assert tick(2, 9, True) == (9, 2)
assert tick(2, 9, False) == (2, 9)
```

The function does not determine whether two registers use multiplexers or enable signals. The returned pair is an architectural observation. In RTL, nonblocking assignments implement simultaneous register updates.

## Components and interconnections

A processor transforms information, memory retains it, switches route it, and peripherals translate between computation and external signals. A bus saves wiring compared with dedicated point-to-point connections but introduces contention. Modern networks-on-chip trade additional routers and buffering for scalable bandwidth.

**When:** shared buses suit small systems with modest traffic. Point-to-point connections suit timing-critical paths; routed fabrics suit many independently active clients. A diagram should label data width, direction, and who owns arbitration, rather than just draw boxes.

## Cost, performance and measurement

Latency is time for one request; throughput is requests per unit time. A pipelined system can have high throughput despite high latency. Execution time = instruction count × cycles per instruction × clock period. These factors are not independent: adding a complicated instruction can reduce instruction count while increasing cycle time.

Example: machine A runs 1 million instructions at CPI 2 and 1 GHz: 2 ms. Machine B runs 800,000 instructions at CPI 3 and 2 GHz: 1.2 ms. Compare time, not clock speed alone.

**Exam check:** Two implementations have different timing but identical ISA effects. Are they equivalent? At the architectural level for ordinary programs, potentially yes; cycle-sensitive peripherals or timing requirements need additional checks.
