# 04 · Memory, addressing and protection

## Memory hierarchy

Registers, SRAM caches, DRAM, and persistent storage differ in capacity, latency, bandwidth and cost. Temporal locality means recently accessed data is likely to be reused; spatial locality means nearby addresses are likely to be accessed.

**Why:** large fast memory is expensive; a small fast level can capture most accesses. **When:** caches suit reusable working sets; streaming workloads may require explicit buffering or different replacement policies. A scratchpad provides software-controlled placement and predictable access at the cost of management.

![Memory hierarchy](images/memory.svg)

```python
def direct_cache(addresses, lines=4, block=4):
    tags = [None] * lines
    hits = 0
    for addr in addresses:
        number = addr // block
        slot = number % lines
        tag = number // lines
        hits += tags[slot] == tag
        tags[slot] = tag
    return hits

assert direct_cache([0, 1, 2, 3]) == 3
assert direct_cache([0, 16, 0, 16]) == 0
```

The second trace repeatedly conflicts even though there are enough total cache lines. Set associativity allows multiple candidate locations, reducing such conflicts with more comparators and replacement state. A write-back cache delays lower-level writes until eviction; write-through updates the lower level immediately.

Average access time = hit time + miss rate × additional miss penalty. A 2 ns hit, 5% misses and 80 ns additional penalty yield 6 ns.

## Virtual addressing

A virtual address divides into a page number and offset. A page table maps pages to physical frames and specifies permissions. A translation lookaside buffer (TLB) caches recent translations. A TLB miss may only require a page-table lookup; a page fault can require operating-system action.

**Why:** isolate processes, relocate memory, and avoid requiring physically contiguous allocation. **When:** use virtual memory for multiprogrammed general-purpose systems. Small bare-metal controllers often omit it to reduce complexity and ensure predictable latency.

For 4 KiB pages, the low 12 bits are offset. Virtual address 0x2345 has page 2 and offset 0x345. If page 2 maps to frame 7, physical address is 0x7345. Segmentation represents variable-sized logical regions; paging uses fixed-size allocation units and reduces external fragmentation.

Historical connection: Atlas was an early influential implementation of virtual memory. Compare its goals with modern address translation, without assuming modern page-table formats applied to it.

**Exam check:** Can a cache hit bypass permission checks? Not safely; the architecture must enforce the appropriate access permissions.
