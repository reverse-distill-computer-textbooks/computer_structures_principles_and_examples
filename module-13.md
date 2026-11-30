# 13 · Bonus: Dedicated controllers, displays and real-time I/O

1971 examples: Whirlwind I (chapter 6), a control-computer design case (7), DEC 338 display computer (25) and IBM 1800 (33).

## Why deadline-driven systems differ

A real-time computer is judged by whether a required result arrives before a deadline, not merely by average throughput. A control system periodically samples sensors, computes an action and updates actuators. A display processor can offload drawing commands from a host so that display refresh does not consume its entire computation budget.

Whirlwind's real-time computing role, IBM 1800's process-control role and DEC 338's specialized display work illustrate different reasons to isolate work that has timing or device-specific requirements.

## Laboratory: event deadlines

~~~python
def simulate(jobs):
    now = 0
    misses = []
    for release, duration, deadline in jobs:
        now = max(now, release) + duration
        if now > deadline:
            misses.append(deadline)
    return misses

assert simulate([(0, 3, 5), (5, 2, 9)]) == []
assert simulate([(0, 7, 5), (5, 2, 9)]) == [5]
~~~

This nonpreemptive scheduling model is deliberately simple. In a hard real-time design, measure worst-case execution time and account for interrupt latency, interference, and blocking. Deadline satisfaction in one simulation is not proof of schedulability.

**When:** dedicated controllers or FPGA pipelines help when bounded latency or parallel peripheral service is important. General-purpose CPUs with device drivers offer flexibility; GPUs are appropriate for parallel rendering, but their timing properties are workload and system dependent.

**Exam question:** Why can a faster average processor be unsuitable for hard real-time control? Its worst-case delay may exceed the deadline.

## Edition history and technological replacement

- **Removed:** the standalone 1971 examples listed above do not appear as standalone chapters in the 1982 contents.
- **Why:** the preface documents the rise of microprocessor systems but gives no specific reason for dropping these papers.
- **Replacement:** integrated microcontrollers, microprocessor-based process control, programmable graphics systems and personal workstations. Compare the 1982 TMS1000 (34), PIC1650 (35), and Alto (33). These represent related engineering directions, not direct replacements of every machine.
- **What survives:** hardware offload, interrupts, deterministic scheduling and separate graphics/IO engines.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
