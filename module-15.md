# 15 · Bonus: Early computer families and distributed systems

1971 examples: IBM 7094 (chapter 41), SDS 910–9300 family (42), Stretch (34), PILOT/NBS multicomputer (35), D825 (36), and RW-400 (38). The older edition also included general surveys of parallel processing and networks (37 and 40).

## Why separate architectural compatibility from scaling?

A computer family reduces the cost of software migration by preserving a programmer-visible interface across machines. A compatible implementation can use a different number of execution units, different memory technology or a different cycle count. Earlier families sometimes evolved gradually with extensions, while planned families explicitly targeted a range of workloads.

Independent processors can cooperate via shared memory or messages. Coordination costs determine whether adding components is worthwhile. Reliability and parallel speed are different motivations: redundant computation may deliberately sacrifice performance to tolerate faults.

## Laboratory: compatibility across implementation widths

~~~python
def reference(a, b):
    return (a+b) & 0xffff

def two_byte_add(a, b):
    low = (a & 255) + (b & 255)
    high = (a >> 8) + (b >> 8) + (low >> 8)
    return ((high & 255) << 8) | (low & 255)

for a in (0, 1, 255, 256, 65535):
    for b in (0, 1, 255, 256, 65535):
        assert reference(a,b) == two_byte_add(a,b)
~~~

This checks a small sample of one operation, not full processor compatibility. A compatibility contract also includes instruction encoding, flags, exception behavior, addressing and I/O where promised.

**When:** stable ISA families suit long-lived software investments. A clean break may be worthwhile when compatibility costs outweigh migration costs. Use multiple processors when work is decomposable or availability requirements justify replication.

**Exam question:** Is equal instruction throughput necessary for ISA compatibility? No, unless timing itself is part of the specified interface.

## Edition history and technological replacement

- **Removed:** the listed 1971 standalone case studies and surveys are absent as dedicated 1982 chapters.
- **Why:** the later preface emphasizes quantitative comparisons of modern families, networks and multiprocessors; no individualized rationale is documented.
- **Replacement:** PDP-8/PDP-11 and System/360–370 family analyses (1982 chapters 46–47 and 51–52), C.mmp and Pluribus (22–23), plus ARPANET, ALOHA and Ethernet (24–26). IBM's System/360 family succeeded its earlier incompatible product lines; this does not imply every research system had a direct commercial successor.
- **What survives:** ISA stability, heterogeneous implementations, distributed coordination, resource contention and fault tolerance.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
