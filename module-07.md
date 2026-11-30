# 07 · Multiprocessors and communication

## Shared versus distributed state

Shared-memory multiprocessors provide access to a common address space; message-passing machines explicitly exchange data. A shared address space is convenient but creates synchronization and consistency requirements. Distributed memory scales capacity and bandwidth but requires data partitioning and communication.

**Why:** single-processor performance and memory bandwidth eventually limit throughput. **When:** shared memory works well for tightly interacting tasks; message passing suits separable workloads and larger systems. Hybrid designs use both.

## Atomicity, coherence and ordering

An increment consists of read, modify and write. Two processors can both read zero, compute one and store one, losing an update. A lock or atomic read-modify-write makes the compound operation indivisible.

```python
counter = 0
a = counter
b = counter
counter = a + 1
counter = b + 1
assert counter == 1  # two attempted updates, one survived
```

Coherence addresses agreement about a single memory location. Memory consistency defines permitted observations across locations and operations. Coherence alone does not provide sequential consistency. A lock needs appropriate acquire/release ordering as well as atomicity.

False sharing happens when two independent variables occupy the same coherence block and writes cause needless invalidations. Padding or partitioning can reduce traffic but wastes storage.

## Scalability limits

Amdahl's law under ideal assumptions: speedup = 1 / (serial_fraction + parallel_fraction / workers). A workload with 10% serial work on 8 processors reaches at most about 4.71× under those assumptions, and tends toward 10× with unlimited workers. Communication and imbalance reduce actual speedup.

```python
def speedup(serial, n):
    return 1 / (serial + (1-serial)/n)

assert round(speedup(.1, 8),2) == 4.71
```

Historical connection: C.mmp explored multiprocessor organization using minicomputers. Its context differs from a current multicore CPU with on-chip caches.

**Exam check:** Why can adding processors slow a program? Contention, synchronization, communication, and scheduling overhead may exceed the saved computation time.
