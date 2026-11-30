# 06 · Pipelining and parallel arithmetic

## Overlap independent work

Instruction execution can be divided into stages such as fetch, decode and execute. A pipeline overlaps different instructions in different stages. Its clock period is constrained by the slowest stage plus register overhead.

**Why:** improve steady-state throughput without building an entire processor for each instruction. **When:** pipelines work well when stages have balanced delays and hazards can be handled economically.

```python
def ideal_cycles(instructions, stages):
    return 0 if instructions == 0 else instructions + stages - 1

assert ideal_cycles(10, 5) == 14
# A five-stage non-overlapping machine would use 50 stage cycles.
```

![Instruction overlap](images/pipeline.svg)

A structural hazard occurs when two stages require one resource. A data hazard occurs when a consumer needs a value not yet produced. Forwarding sends a result directly to a dependent stage; stalling waits until it is ready. A control hazard follows a branch whose destination is not yet known; prediction and flushing allow speculative work.

For a five-stage pipeline with a 1 ns cycle, ten independent instructions finish in 14 ns; each has roughly 5 ns latency. If one branch causes three bubbles, total time becomes 17 ns in this simple model.

## Vector and array computation

Scalar instructions operate on one data element at a time. Vector instructions describe operations across many elements; SIMD lanes perform the same operation on multiple elements. An array processor coordinates many arithmetic units. These approaches differ from simply raising clock frequency.

**When:** use data parallelism for regular numeric kernels with many independent elements. Irregular control, pointer chasing, or memory bandwidth limits reduce utilization.

```python
def dot_scalar(a, b):
    return sum(x*y for x,y in zip(a,b))

def dot_lanes(a,b,width=4):
    lanes = [0]*width
    for i,(x,y) in enumerate(zip(a,b)):
        lanes[i%width] += x*y
    return sum(lanes)

assert dot_scalar([1,2,3],[4,5,6]) == dot_lanes([1,2,3],[4,5,6])
```

The lane model assumes exact integer arithmetic; floating-point reductions can produce different rounding when reordered. Historical connection: ILLIAC IV explored parallel array computation; modern GPU execution adds different programming, scheduling and memory mechanisms.

**Exam check:** Why doesn't doubling lanes guarantee double speed? Memory bandwidth, serial work, imbalance and synchronization overhead can dominate.
