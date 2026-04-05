# Arithmetics.
Command line tool to compute very large number of famous sequences.

## Tool.
Each sequence "family" will create its own sub folder in the `RESULT_PATH` (`.env`).

It will run indefinitely, until the user breaks the loop with a keyboard interrupt (`CTRL` + `C`).

## Fibonacci.
Use an iterative approach to compute the recursive sequence:
```maths
F(n + 2) = F(n + 1) + F(n)
```
