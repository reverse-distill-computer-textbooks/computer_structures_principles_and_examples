# 08 · Computer networks and reliable systems

## Packet switching

Circuit switching reserves a path; packet switching statistically shares links by sending units of data. Packets carry addressing and control information and may queue, arrive out of order or be lost.

**Why:** interactive computer communication is often bursty. Sharing capacity improves utilization when sources are not all active. **When:** packet switching works for general data communication; reserved capacity can be valuable for predictable timing.

A 1500-byte packet on a 10 Mbit/s link takes 1.2 ms to serialize, excluding headers not counted in those bytes, propagation and queues. Increasing bandwidth cannot remove propagation delay.

## Random access and retransmission

Shared-medium networks require rules for deciding when stations may transmit. ALOHA illustrates a decentralized approach where collisions can require random retries. Ethernet historically used collision detection on shared wired media; switched full-duplex Ethernet does not use that collision mechanism.

A checksum detects some corrupt messages, but cannot guarantee detection of all errors. Sequence numbers distinguish retransmissions; acknowledgements and timers permit recovery. A lost acknowledgement can produce a duplicate even if the original packet arrived.

```python
seen = set()
delivered = []
def receive(seq, payload):
    if seq not in seen:
        seen.add(seq)
        delivered.append(payload)
    return seq  # ACK even when duplicate
receive(1, "A")
receive(1, "A")
assert delivered == ["A"]
```

This toy receiver lacks finite sequence-number wraparound, session identity and bounded memory; real protocols must address those issues.

## Fault tolerance and redundancy

Parity detects odd numbers of changed bits in its protected word, but not even numbers. Error-correcting codes add redundancy to recover from specified fault patterns. Replicated processors may vote on results but require independent failure assumptions and a reliable voter.

**When:** choose detection when retry is cheap; correction when retry is costly; replication when availability demands justify hardware and coordination overhead. Three replicas cannot fix a software error shared by every replica.

**Exam check:** Does reliable delivery imply exactly-once application effects? Not necessarily; applications may need persistent deduplication or idempotent operations.
