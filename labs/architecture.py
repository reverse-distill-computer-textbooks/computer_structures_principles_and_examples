"""Independent teaching models, not emulators of historical hardware."""
from dataclasses import dataclass, field


def add_sliced(a, b, cin=0, *, width=12, slice_bits=4):
    """Return (masked sum, final carry, per-slice (result, carry))."""
    if width <= 0 or slice_bits <= 0 or width % slice_bits or cin not in (0, 1):
        raise ValueError("require whole slices and binary carry")
    mask = (1 << slice_bits) - 1
    result, trace = 0, []
    for shift in range(0, width, slice_bits):
        total = ((a >> shift) & mask) + ((b >> shift) & mask) + cin
        digit, cin = total & mask, total >> slice_bits
        result |= digit << shift
        trace.append((digit, cin))
    return result, cin, trace


@dataclass
class PDP8Subset:
    """4K word addresses; only TAD, CLA CLL and HLT are implemented."""
    mem: dict[int, int]
    pc: int = 0o200
    ac: int = 0
    link: int = 0
    halted: bool = False
    mask = 0o7777

    def instruction(self):
        if self.halted:
            raise RuntimeError("halted")
        fetch_pc = self.pc
        ins = self.mem.get(fetch_pc, 0) & self.mask
        self.pc = (fetch_pc + 1) & self.mask
        trace = [("FETCH", fetch_pc), ("DECODE", ins)]
        if ins == 0o7300:  # CLA CLL
            self.ac = self.link = 0
        elif ins == 0o7402:  # HLT, alone
            self.halted = True
        elif ins >> 9 == 1:  # TAD
            ea = (ins & 0o177) | ((fetch_pc & 0o7600) if ins & 0o200 else 0)
            if ins & 0o400:
                ptr = self.mem.get(ea, 0) & self.mask
                if 0o10 <= ea <= 0o17:
                    ptr = (ptr + 1) & self.mask
                    self.mem[ea] = ptr
                    trace.append(("AUTOINDEX_WRITE", ea, ptr))
                ea = ptr
            trace.append(("OPERAND", ea))
            total = self.ac + (self.mem.get(ea, 0) & self.mask)
            self.ac = total & self.mask
            self.link ^= total >> 12
        else:
            raise NotImplementedError(f"instruction {ins:04o}")
        trace.append(("BOUNDARY", self.pc, self.ac, self.link))
        return trace


def tad_program():
    words = [0o7300, 0o1020, 0o1021, 0o1020, 0o1021, 0o7402]
    return PDP8Subset({0o20: 0o7777, 0o21: 1,
                       **{0o200 + i: word for i, word in enumerate(words)}})


@dataclass
class MicroSequencer:
    """Simplified word addresses with fall-through, branch, call and return."""
    pc: int = 0
    depth: int = 5
    stack: list[int] = field(default_factory=list)

    def step(self, op="next", target=None, *, condition=True):
        if op not in ("next", "jump", "call", "return"):
            raise ValueError("unknown operation")
        if condition and op in ("jump", "call") and not (
            isinstance(target, int) and 0 <= target < 4096
        ):
            raise ValueError("invalid target")
        fallthrough = (self.pc + 1) & 0xFFF
        if condition and op == "call":
            if len(self.stack) >= self.depth:
                raise OverflowError("microstack full")
            self.stack.append(fallthrough)
            self.pc = target
        elif condition and op == "jump":
            self.pc = target
        elif condition and op == "return":
            if not self.stack:
                raise IndexError("microstack empty")
            self.pc = self.stack.pop()
        else:
            self.pc = fallthrough
        return self.pc


def interleaved_starts(addresses, banks=4, busy_cycles=4):
    """Schedule one request stream, without skipping a blocked request."""
    if banks < 1 or busy_cycles < 1:
        raise ValueError("banks and busy time must be positive")
    free = [0] * banks
    cycle = 0
    starts = []
    for address in addresses:
        bank = address % banks  # addresses here count interleave units, not bytes
        start = max(cycle, free[bank])
        starts.append(start)
        free[bank] = start + busy_cycles
        cycle = start + 1
    return starts


@dataclass
class RegisterTags:
    """One broadcast per call; execution units and retirement are not modeled."""
    values: dict[str, int]
    latest: dict[str, str] = field(default_factory=dict)

    def issue(self, tag, dest, *sources):
        # Read source bindings before changing the destination mapping.
        operands = [self.latest[r] if r in self.latest else self.values[r]
                    for r in sources]
        self.latest[dest] = tag
        return operands

    def broadcast(self, tag, value, waiting):
        for operands in waiting:
            for i, operand in enumerate(operands):
                if operand == tag:
                    operands[i] = value
        for reg, producer in list(self.latest.items()):
            if producer == tag:
                self.values[reg] = value
                del self.latest[reg]


def segmented_address(segment, offset):
    """The original 8086's 20 physical address pins, not later x86 A20."""
    if not 0 <= segment <= 0xFFFF or not 0 <= offset <= 0xFFFF:
        raise ValueError("segment and offset must fit in 16 bits")
    return ((segment << 4) + offset) & 0xFFFFF


def rx_address(displacement, base_reg, index_reg, gprs):
    """Basic System/360 RX effective address using 24 address bits."""
    if not (0 <= displacement <= 0xFFF and 0 <= base_reg < 16 and
            0 <= index_reg < 16 and len(gprs) == 16):
        raise ValueError("invalid RX fields or register set")
    base = gprs[base_reg] if base_reg else 0
    index = gprs[index_reg] if index_reg else 0
    return (base + index + displacement) & 0xFFFFFF


if __name__ == "__main__":
    cpu = tad_program()
    while not cpu.halted:
        *_, (_, pc, ac, link) = cpu.instruction()
        print(f"PDP-8  next PC={pc:04o}  AC={ac:04o}  L={link}")
    print("Am2900 teaching carry trace:", add_sliced(0xFFF, 1))
    print("IBM teaching byte serial:", add_sliced(0x00FFFFFE, 3, width=32, slice_bits=8))
    print("Bank starts (unit stride / stride four):",
          interleaved_starts(range(8)), interleaved_starts(range(0, 32, 4)))
    print(f"8086 FFFF:0010 -> {segmented_address(0xFFFF, 0x10):05X}")
