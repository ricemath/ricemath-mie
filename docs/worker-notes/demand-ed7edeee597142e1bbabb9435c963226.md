Plan: add Java Measured overloads and xxxPropagate methods in Mie.java for the 18 in-scope functions of docs/uncertainty-scope.md.
Shared binding: Uncertain.propagateAll (arrays, correlation matrix, n outputs); old Uncertain.propagate delegates to it.
Complex inputs: new record MeasuredComplex; relativeIndex returns MeasuredResult[] (real, imaginary).
Test: java/src/test/java/com/ricemath/mie/OverloadTest.java (plain Java main, no pytest in this project), added to tools/gate.sh.
