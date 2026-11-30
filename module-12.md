# 12 · Bonus: Decimal business machines and desktop calculators

1971 examples: IBM 1401 (chapter 18) and Olivetti Programma 101 (chapter 19). The older book presented business records and programmable desk calculators as distinct architectural niches.

## Variable-length data and decimal computation

Business records contain names, decimal amounts, dates and fields of varying widths. The IBM 1401 employed character-addressed storage and word marks to delimit fields. A machine could process decimal digit strings directly, avoiding a fixed binary word boundary. This contrasts with a binary scientific computer whose arithmetic typically operates on fixed-size words.

Exact decimal arithmetic matters when the required semantics are decimal, not because binary integers are intrinsically inaccurate. Binary floating point cannot exactly represent many decimal fractions, but scaled binary integers can represent fixed units such as cents exactly.

~~~python
from decimal import Decimal
price = Decimal("19.95")
tax = Decimal("0.05")
total = (price * (1 + tax)).quantize(Decimal("0.01"))
assert total == Decimal("20.95")

# A fixed-point representation is another option:
cents = 1995
assert cents + 105 == 2100
~~~

A programmable calculator such as Programma 101 combined a small program store with a keyboard and a compact output mechanism. Unlike a nonprogrammable calculator, it could replay an operation sequence. Unlike a general-purpose time-sharing machine, it targeted local numerical work with an accessible interface.

**When:** use decimal types where accounting rules demand decimal rounding; use fixed point for bounded scales, and binary floating point for suitable scientific workloads. A small programmable appliance remains useful when predictable workflows matter more than generality.

**Exam question:** Why does decimal hardware not eliminate rounding policy? Division and multiplication can produce more digits than the permitted representation.

## Edition history and technological replacement

- **Removed:** standalone IBM 1401 and Programma 101 chapters from 1971 are not listed in 1982.
- **Why:** no specific editorial explanation is documented. The preface describes growth of calculator and microcomputer industries; newer systems represent more current implementations.
- **Replacement:** compatible byte-oriented business systems such as System/360 and System/370, with decimal facilities; programmable microprocessor-based calculators and desktop computers. The later book retains HP 9100A (chapter 48) and expands calculator coverage with HP 9800-series (49) and HP 9845A (31). It does not remove calculators as a topic.
- **What survives:** decimal types, variable-length fields, interactive programming and local personal computation.

Sources for edition comparison: [1971 contents](https://ed-thelen.org/comp-hist/bell-71-t-o-c.html); [1982 edition and preface, author’s publication archive](https://gordonbell.azurewebsites.net/CyberMuseumPubs.htm). The examples and engineering interpretations are original. Absence as a standalone chapter does not establish absence of every mention.
