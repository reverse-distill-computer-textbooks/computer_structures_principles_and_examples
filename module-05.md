# 05 · I/O and asynchronous events

## Polling, interrupts and DMA

A device controller exposes status, data and control registers. Polling repeatedly examines status; interrupts notify the processor when service is needed. Direct memory access (DMA) lets a controller transfer data between memory and a device without the CPU copying each item.

**Why:** slow and irregular peripherals should not dominate CPU time. **When:** polling works for short waits or dedicated real-time loops; interrupts suit infrequent events; DMA suits large transfers. High-rate interrupt streams may benefit from batching or polling.

A CPU polling every microsecond uses one million checks per second even if a device responds once per millisecond. Interrupts avoid most checks but incur handler overhead and possible latency variation.

```python
from collections import deque
pending = deque()
received = []

def device_event(value):
    pending.append(value)

def interrupt_handler():
    while pending:
        received.append(pending.popleft())

device_event(4)
device_event(9)
interrupt_handler()
assert received == [4, 9]
```

This sequential model omits concurrent access, device acknowledgement and interrupt masking. In real hardware, status bits can be sticky, level-triggered or edge-triggered; clearing a bit at the wrong moment can lose an event.

## Shared buses and arbitration

Multiple masters must agree on who may issue a transaction. Fixed priority is simple but can starve low-priority requesters. Round-robin arbitration improves fairness at the cost of state. Burst transfers amortize setup overhead but may increase other masters' latency.

Memory-mapped I/O uses ordinary load/store addresses to access devices. Port-mapped I/O uses a distinct address space and instructions. Device accesses can have side effects and must obey ordering requirements. For DMA on a non-coherent system, software must clean or invalidate caches as appropriate and use the required memory barriers.

Historical connection: channel-based I/O on large systems offloaded peripheral work to specialized controllers. Modern DMA engines preserve the same basic motivation.

**Exam check:** Does DMA eliminate CPU involvement? No; software configures transfers, coordinates ownership and handles completion/errors.
