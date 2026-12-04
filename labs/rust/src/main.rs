//! Independent teaching models, not emulators of historical hardware.
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
struct Sliced {
    sum: u64,
    carry: u8,
    trace: Vec<(u64, u8)>,
}

fn add_sliced(
    a: u64,
    b: u64,
    mut carry: u8,
    width: u32,
    bits: u32,
) -> Result<Sliced, &'static str> {
    if width == 0 || width > 64 || bits == 0 || width % bits != 0 || carry > 1 {
        return Err("require whole slices, width 1..=64, and binary carry");
    }
    let mask = (1u128 << bits) - 1;
    let mut sum = 0;
    let mut trace = Vec::new();
    for shift in (0..width).step_by(bits as usize) {
        let total =
            (u128::from(a >> shift) & mask) + (u128::from(b >> shift) & mask) + u128::from(carry);
        let digit = (total & mask) as u64;
        carry = (total >> bits) as u8;
        sum |= digit << shift;
        trace.push((digit, carry));
    }
    Ok(Sliced { sum, carry, trace })
}

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Fetch(u16),
    Decode(u16),
    AutoindexWrite(u16, u16),
    Operand(u16),
    Boundary(u16, u16, u8),
}

struct Pdp8 {
    mem: [u16; 4096],
    pc: u16,
    ac: u16,
    link: u8,
    halted: bool,
}
impl Pdp8 {
    const MASK: u16 = 0o7777;
    fn new(entries: &[(u16, u16)], pc: u16) -> Self {
        let mut mem = [0; 4096];
        for &(address, word) in entries {
            mem[usize::from(address & Self::MASK)] = word & Self::MASK;
        }
        Self {
            mem,
            pc: pc & Self::MASK,
            ac: 0,
            link: 0,
            halted: false,
        }
    }
    fn instruction(&mut self) -> Result<Vec<Event>, &'static str> {
        if self.halted {
            return Err("halted");
        }
        let fetched = self.pc;
        let ins = self.mem[usize::from(fetched)];
        self.pc = (fetched + 1) & Self::MASK;
        let mut trace = vec![Event::Fetch(fetched), Event::Decode(ins)];
        match ins {
            0o7300 => {
                self.ac = 0;
                self.link = 0;
            }
            0o7402 => self.halted = true,
            _ if ins >> 9 == 1 => {
                let mut ea = (ins & 0o177)
                    | if ins & 0o200 != 0 {
                        fetched & 0o7600
                    } else {
                        0
                    };
                if ins & 0o400 != 0 {
                    let mut ptr = self.mem[usize::from(ea)];
                    if (0o10..=0o17).contains(&ea) {
                        ptr = (ptr + 1) & Self::MASK;
                        self.mem[usize::from(ea)] = ptr;
                        trace.push(Event::AutoindexWrite(ea, ptr));
                    }
                    ea = ptr;
                }
                trace.push(Event::Operand(ea));
                let total = self.ac + self.mem[usize::from(ea)];
                self.ac = total & Self::MASK;
                self.link ^= (total >> 12) as u8;
            }
            _ => return Err("instruction outside teaching subset"),
        }
        trace.push(Event::Boundary(self.pc, self.ac, self.link));
        Ok(trace)
    }
}
fn tad_program() -> Pdp8 {
    Pdp8::new(
        &[
            (0o20, 0o7777),
            (0o21, 1),
            (0o200, 0o7300),
            (0o201, 0o1020),
            (0o202, 0o1021),
            (0o203, 0o1020),
            (0o204, 0o1021),
            (0o205, 0o7402),
        ],
        0o200,
    )
}

#[derive(Clone, Copy)]
enum MicroOp {
    Next,
    Jump(u16),
    Call(u16),
    Return,
}
struct MicroSequencer {
    pc: u16,
    depth: usize,
    stack: Vec<u16>,
}
impl MicroSequencer {
    fn new(pc: u16, depth: usize) -> Self {
        Self {
            pc: pc & 0xfff,
            depth,
            stack: Vec::new(),
        }
    }
    fn step(&mut self, op: MicroOp, condition: bool) -> Result<u16, &'static str> {
        let fallthrough = (self.pc + 1) & 0xfff;
        self.pc = if !condition {
            fallthrough
        } else {
            match op {
                MicroOp::Next => fallthrough,
                MicroOp::Jump(t) | MicroOp::Call(t) if t >= 4096 => return Err("invalid target"),
                MicroOp::Jump(t) => t,
                MicroOp::Call(t) => {
                    if self.stack.len() >= self.depth {
                        return Err("microstack full");
                    }
                    self.stack.push(fallthrough);
                    t
                }
                MicroOp::Return => self.stack.pop().ok_or("microstack empty")?,
            }
        };
        Ok(self.pc)
    }
}

fn interleaved_starts(
    addresses: impl IntoIterator<Item = usize>,
    banks: usize,
    busy: usize,
) -> Result<Vec<usize>, &'static str> {
    if banks == 0 || busy == 0 {
        return Err("banks and busy time must be positive");
    }
    let mut free = vec![0; banks];
    let mut cycle = 0usize;
    let mut starts = Vec::new();
    for address in addresses {
        let bank = address % banks;
        let start = cycle.max(free[bank]);
        starts.push(start);
        free[bank] = start.checked_add(busy).ok_or("cycle overflow")?;
        cycle = start.checked_add(1).ok_or("cycle overflow")?;
    }
    Ok(starts)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operand {
    Waiting(&'static str),
    Value(i64),
}
struct RegisterTags {
    values: BTreeMap<&'static str, i64>,
    latest: BTreeMap<&'static str, &'static str>,
}
impl RegisterTags {
    fn new(values: &[(&'static str, i64)]) -> Self {
        Self {
            values: values.iter().copied().collect(),
            latest: BTreeMap::new(),
        }
    }
    fn issue(&mut self, tag: &'static str, dest: &'static str, sources: &[&str]) -> Vec<Operand> {
        // Capture source bindings before renaming the destination.
        let operands = sources
            .iter()
            .map(|&r| match self.latest.get(r) {
                Some(&producer) => Operand::Waiting(producer),
                None => Operand::Value(self.values[r]),
            })
            .collect();
        self.latest.insert(dest, tag);
        operands
    }
    fn broadcast(&mut self, tag: &str, value: i64, waiting: &mut [Vec<Operand>]) {
        for operands in waiting {
            for operand in operands {
                if matches!(*operand, Operand::Waiting(t) if t == tag) {
                    *operand = Operand::Value(value);
                }
            }
        }
        let values = &mut self.values;
        self.latest.retain(|&reg, producer| {
            if *producer != tag {
                true
            } else {
                values.insert(reg, value);
                false
            }
        });
    }
}

fn segmented_address(segment: u16, offset: u16) -> u32 {
    ((u32::from(segment) << 4) + u32::from(offset)) & 0xfffff
}
fn rx_address(
    displacement: u16,
    base_reg: usize,
    index_reg: usize,
    gprs: &[u32; 16],
) -> Result<u32, &'static str> {
    if displacement > 0xfff || base_reg >= 16 || index_reg >= 16 {
        return Err("invalid RX fields");
    }
    let field = |r: usize| if r == 0 { 0 } else { u64::from(gprs[r]) };
    Ok(((field(base_reg) + field(index_reg) + u64::from(displacement)) & 0xffffff) as u32)
}

fn main() {
    let mut cpu = tad_program();
    while !cpu.halted {
        let trace = cpu.instruction().expect("supported example");
        if let Some(Event::Boundary(pc, ac, link)) = trace.last() {
            println!("PDP-8  next PC={pc:04o}  AC={ac:04o}  L={link}");
        }
    }
    let s = add_sliced(0xfff, 1, 0, 12, 4).unwrap();
    println!(
        "Am2900 teaching carry trace: {:?}",
        (s.sum, s.carry, s.trace)
    );
    let s = add_sliced(0x00fffffe, 3, 0, 32, 8).unwrap();
    println!("IBM teaching byte serial: {:?}", (s.sum, s.carry, s.trace));
    println!(
        "Bank starts (unit stride / stride four): {:?} {:?}",
        interleaved_starts(0..8, 4, 4).unwrap(),
        interleaved_starts((0..32).step_by(4), 4, 4).unwrap()
    );
    println!("8086 FFFF:0010 -> {:05X}", segmented_address(0xffff, 0x10));

    // Quiet demonstrations for the models not printed by the Python CLI.
    let mut s = MicroSequencer::new(0x12, 5);
    assert_eq!(s.step(MicroOp::Call(0x50), true), Ok(0x50));
    assert_eq!(s.step(MicroOp::Return, true), Ok(0x13));
    assert_eq!(s.step(MicroOp::Jump(0), false), Ok(0x14));
    assert_eq!(s.step(MicroOp::Next, true), Ok(0x15));
    assert_eq!(rx_address(0x108, 0, 0, &[0; 16]), Ok(0x108));
    let mut r = RegisterTags::new(&[("F0", 6)]);
    assert_eq!(r.issue("A", "F0", &["F0"]), vec![Operand::Value(6)]);
    let mut read = [r.issue("B", "F2", &["F0"])];
    r.broadcast("A", 7, &mut read);
    assert_eq!(read[0], vec![Operand::Value(7)]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pdp8_tad_toggles_link() {
        let mut cpu = tad_program();
        for (ac, link) in [(0, 0), (0o7777, 0), (0, 1), (0o7777, 1), (0, 0), (0, 0)] {
            cpu.instruction().unwrap();
            assert_eq!((cpu.ac, cpu.link), (ac, link));
        }
        assert!(cpu.halted);
        assert_eq!(cpu.instruction(), Err("halted"));
    }
    #[test]
    fn pdp8_current_page_uses_fetch_address() {
        let mut cpu = Pdp8::new(&[(0o377, 0o1220), (0o220, 5), (0o420, 7)], 0o377);
        assert_eq!(
            cpu.instruction().unwrap().last(),
            Some(&Event::Boundary(0o400, 5, 0))
        );
    }
    #[test]
    fn pdp8_autoindex_wraps() {
        let mut cpu = Pdp8::new(&[(0o200, 0o1410), (0o10, 0o7777), (0, 5)], 0o200);
        assert!(cpu
            .instruction()
            .unwrap()
            .contains(&Event::AutoindexWrite(0o10, 0)));
        assert_eq!((cpu.mem[0o10], cpu.ac), (0, 5));
    }
    #[test]
    fn slices_against_wide_addition() {
        let mut seed = 29u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed
        };
        for (width, bits) in [(12, 4), (20, 4), (32, 8), (64, 64)] {
            let mask = u64::MAX >> (64 - width);
            for _ in 0..500 {
                let (a, b, carry) = (next() & mask, next() & mask, (next() >> 63) as u8);
                let result = add_sliced(a, b, carry, width, bits).unwrap();
                assert_eq!(
                    u128::from(result.sum) | (u128::from(result.carry) << width),
                    u128::from(a) + u128::from(b) + u128::from(carry)
                );
            }
        }
        assert_eq!(
            add_sliced(u64::MAX, 1, 0, 64, 64).unwrap().trace,
            vec![(0, 1)]
        );
        let s = add_sliced(0xfff, 1, 0, 12, 4).unwrap();
        assert_eq!((s.sum, s.carry, s.trace), (0, 1, vec![(0, 1); 3]));
        let s = add_sliced(0x00fffffe, 3, 0, 32, 8).unwrap();
        assert_eq!(
            (s.sum, s.carry, s.trace),
            (0x01000001, 0, vec![(1, 1), (0, 1), (0, 1), (1, 0)])
        );
        assert!(add_sliced(0, 0, 0, 10, 4).is_err());
    }
    #[test]
    fn sequencer_nested_calls_and_errors() {
        use MicroOp::*;
        let mut s = MicroSequencer::new(0x12, 2);
        for (op, pc) in [(Call(0x50), 0x50), (Call(0x90), 0x90)] {
            assert_eq!(s.step(op, true), Ok(pc));
        }
        assert_eq!(s.step(Call(0x100), true), Err("microstack full"));
        for pc in [0x51, 0x13] {
            assert_eq!(s.step(Return, true), Ok(pc));
        }
        assert_eq!(s.step(Jump(0xabc), false), Ok(0x14));
        s.pc = 4095;
        assert_eq!(s.step(Next, true), Ok(0));
        assert_eq!(s.step(Return, true), Err("microstack empty"));
    }
    #[test]
    fn banks_interleave_and_conflict() {
        assert_eq!(
            interleaved_starts(0..8, 4, 4).unwrap(),
            (0..8).collect::<Vec<_>>()
        );
        assert_eq!(
            interleaved_starts((0..32).step_by(4), 4, 4).unwrap(),
            (0..32).step_by(4).collect::<Vec<_>>()
        );
    }
    #[test]
    fn older_tag_forwards_without_clobbering_younger_result() {
        use Operand::*;
        let mut r = RegisterTags::new(&[("F0", 0), ("F2", 6), ("F4", 7)]);
        assert_eq!(r.issue("M", "F0", &["F2", "F4"]), vec![Value(6), Value(7)]);
        let old = r.issue("A", "F2", &["F0", "F2"]);
        assert_eq!(r.issue("B", "F0", &["F4"]), vec![Value(7)]);
        let new = r.issue("C", "F4", &["F0"]);
        let mut waiting = [old, new];
        r.broadcast("B", 7, &mut waiting);
        r.broadcast("M", 42, &mut waiting);
        assert_eq!(waiting, [vec![Value(42), Value(6)], vec![Value(7)]]);
        assert_eq!(r.values["F0"], 7);
    }
    #[test]
    fn segmented_alias_and_twenty_bit_wrap() {
        assert_eq!(
            segmented_address(0x1234, 0x10),
            segmented_address(0x1235, 0)
        );
        assert_eq!(segmented_address(0xffff, 0x10), 0);
    }
    #[test]
    fn rx_zero_fields_and_twenty_four_bit_wrap() {
        let mut regs = [0; 16];
        regs[0] = 0x888;
        regs[3] = 0x120000;
        regs[4] = 0xa0;
        assert_eq!(rx_address(0x108, 3, 4, &regs), Ok(0x1201a8));
        assert_eq!(rx_address(0x108, 0, 0, &regs), Ok(0x108));
        regs[3] = 0xffffff;
        assert_eq!(rx_address(2, 3, 0, &regs), Ok(1));
    }
}
