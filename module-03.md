# 03 · Datapaths and microprogrammed control

## Register-transfer design

A datapath consists of registers, an ALU, multiplexers and storage interfaces. The controller chooses which operands reach the ALU and which registers capture the result. Separating data movement from control makes instruction behavior easier to reason about.

**Why:** one ALU can serve many operations instead of duplicating hardware. **When:** a multicycle datapath is attractive for small cores; a wider parallel datapath trades area for instruction throughput.

```systemverilog
module accum(input logic clk, rst, load, add,
             input logic [7:0] data,
             output logic [7:0] q);
  always_ff @(posedge clk) begin
    if (rst) q <= 0;
    else if (load) q <= data;
    else if (add) q <= q + data;
  end
endmodule
```

This simplified datapath defines priority if both control signals assert. A real controller may instead forbid that combination and assert the invariant.

## Hardwired versus microcoded control

Hardwired control uses combinational logic and state registers to generate control signals. Microprogramming stores control words in a control store; a microsequencer chooses the next control address. Each microinstruction may command several independent register transfers.

**Why:** complex instruction behavior can be expressed as a reusable sequence rather than a sprawling control network. **When:** microcode is useful for complicated instructions, compatibility, or controlled implementation changes. Hardwired control is often preferable for small, regular, high-speed operations. Modern processors can use both.

Imagine a LOAD implemented by three microsteps: issue address, wait for memory, commit result. The waiting step must repeat until the memory response arrives. Without that handshake, a slow memory produces stale data. Horizontal microcode encodes many independent signals explicitly; vertical encodings save store bits but need decoding and may constrain simultaneous actions.

## Bit slicing

Build a wide ALU by connecting narrow slices. Each slice consumes a carry from its neighbor and produces a carry for the next. The AMD Am2900 family illustrates how modular components let designers choose word width.

```python
def add_sliced(a, b, slices=4):
    result = carry = 0
    for i in range(slices):
        shift = i * 4
        s = ((a >> shift) & 15) + ((b >> shift) & 15) + carry
        result |= (s & 15) << shift
        carry = s >> 4
    return result, carry

assert add_sliced(0xffff, 1) == (0, 1)
```

**When:** slicing was valuable when a full-width processor did not fit economically on one chip. Ripple carry delay grows with the number of slices; carry lookahead reduces the dependency at extra logic cost. Today synthesis tools usually construct arithmetic logic automatically, but slicing is still useful for datapath partitioning.

**Exam check:** Is a microinstruction the same as a machine instruction? No. Microinstructions implement internal operations; the ISA is the externally visible contract.
