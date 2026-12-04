import json
from pathlib import Path
import random
import re
import unittest

from labs.architecture import (
    MicroSequencer, PDP8Subset, RegisterTags, add_sliced, interleaved_starts,
    rx_address, segmented_address, tad_program,
)

ROOT = Path(__file__).resolve().parents[1]


class ArchitectureTests(unittest.TestCase):
    def test_pdp8_link_toggles_not_assigns(self):
        cpu = tad_program()
        got = [cpu.instruction()[-1][2:] for _ in range(6)]
        self.assertEqual(got, [(0, 0), (0o7777, 0), (0, 1),
                               (0o7777, 1), (0, 0), (0, 0)])
        self.assertTrue(cpu.halted)
        with self.assertRaises(RuntimeError):
            cpu.instruction()

    def test_pdp8_current_page_uses_instruction_address(self):
        cpu = PDP8Subset({0o377: 0o1220, 0o220: 5, 0o420: 7}, pc=0o377)
        self.assertEqual(cpu.instruction()[-1], ("BOUNDARY", 0o400, 5, 0))

    def test_pdp8_autoindex_and_memory_wrap(self):
        cpu = PDP8Subset({0o200: 0o1410, 0o10: 0o7777, 0: 5})
        trace = cpu.instruction()
        self.assertIn(("AUTOINDEX_WRITE", 0o10, 0), trace)
        self.assertEqual((cpu.mem[0o10], cpu.ac), (0, 5))

    def test_slices_against_plain_addition(self):
        rng = random.Random(29)
        for width, bits in [(12, 4), (20, 4), (32, 8)]:
            for _ in range(500):
                a, b = [rng.randrange(1 << width) for _ in range(2)]
                cin = rng.randrange(2)
                result, carry, _ = add_sliced(a, b, cin, width=width, slice_bits=bits)
                self.assertEqual(result | (carry << width), a + b + cin)
        self.assertEqual(add_sliced(0xFFF, 1), (0, 1, [(0,1)] * 3))
        self.assertEqual(add_sliced(0x00FFFFFE, 3, width=32, slice_bits=8),
                         (0x01000001, 0, [(1,1), (0,1), (0,1), (1,0)]))

    def test_sequencer_nested_call_not_taken_and_wrap(self):
        s = MicroSequencer(0x12)
        self.assertEqual([s.step("call", 0x50), s.step("call", 0x90),
                          s.step("return"), s.step("return")], [0x50,0x90,0x51,0x13])
        self.assertEqual(s.step("jump", 0xABC, condition=False), 0x14)
        s.pc = 4095
        self.assertEqual(s.step(), 0)
        with self.assertRaises(IndexError):
            s.step("return")

    def test_banks_improve_throughput_not_service_time(self):
        self.assertEqual(interleaved_starts(range(8)), list(range(8)))
        self.assertEqual(interleaved_starts(range(0, 32, 4)), list(range(0, 32, 4)))

    def test_older_tag_forwards_without_overwriting_younger_destination(self):
        r = RegisterTags({"F0": 0, "F2": 6, "F4": 7})
        self.assertEqual(r.issue("M", "F0", "F2", "F4"), [6, 7])
        old_reader = r.issue("A", "F2", "F0", "F2")
        younger = r.issue("B", "F0", "F4")
        new_reader = r.issue("C", "F4", "F0")
        self.assertEqual(younger, [7])
        r.broadcast("B", 7, [old_reader, new_reader])
        r.broadcast("M", 42, [old_reader, new_reader])
        self.assertEqual((old_reader, new_reader, r.values["F0"]), ([42, 6], [7], 7))

    def test_8086_address_alias_and_wrap(self):
        self.assertEqual(segmented_address(0x1234, 0x10), segmented_address(0x1235, 0))
        self.assertEqual(segmented_address(0xFFFF, 0x10), 0)

    def test_system360_rx_zero_field_and_wrap(self):
        regs = [0x888] + [0] * 15
        regs[3], regs[4] = 0x120000, 0xA0
        self.assertEqual(rx_address(0x108, 3, 4, regs), 0x1201A8)
        self.assertEqual(rx_address(0x108, 0, 0, regs), 0x108)
        regs[3] = 0xFFFFFF
        self.assertEqual(rx_address(2, 3, 0, regs), 1)

    def test_catalog_and_local_assets(self):
        book = json.loads((ROOT / "book.json").read_text())
        chapters = [c for p in book["parts"] for s in p["sections"] for c in s["chapters"]]
        self.assertEqual([c["number"] for c in chapters], list(range(1,53)))
        self.assertEqual([m["id"] for m in book["modules"]], [f"{n:02}" for n in range(1,16)])
        paths = set()
        for e in chapters + book["modules"]:
            if "path" not in e:
                continue
            p = ROOT / e["path"]
            self.assertNotIn(p, paths)
            paths.add(p)
            doc = p.read_text()
            self.assertRegex(doc, r"\A# \S")
            for alt, path in re.findall(r"(!?)\[[^\]]+\]\(([^\s)]+)\)", doc):
                new_note = "number" in e
                if new_note and path.startswith("#"):
                    self.assertIn(path[1:], ["labs", "index", *(x["id"] for x in chapters + book["modules"])])
                if new_note and path.startswith(("images/","labs/")):
                    self.assertTrue(((p.parent if path.startswith(".") else ROOT) / path).is_file(), path)
                if alt and not path.startswith(("http://","https://")):
                    self.assertTrue(((p.parent if path.startswith(".") else ROOT) / path).is_file(), path)


if __name__ == "__main__":
    unittest.main()
