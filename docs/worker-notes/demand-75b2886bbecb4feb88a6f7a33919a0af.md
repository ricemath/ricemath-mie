Worker notes: MIE-PERL-LICENCE-FILE-HAS-THE-APACHE-TEXT

- perl/LICENSE already holds the full Apache text and perl/t/23-licence.t already exists (earlier commits on this branch).
- Retained review findings were perlcritic findings on perl/t/23-licence.t: die instead of croak (lines 15, 17) and a regex without /x (line 25).
- Fixed perl/t/23-licence.t: croak, and /xms on the MIT regex. Applied perltidy layout.
- Focused checks passed: perlcritic on the file (source OK), perltidy -st shows no diff, prove on the file (3 tests, PASS).
- Whole gate not run (time limit); the factory runs it on the head.
- Last line: committed the fix; nothing left in this run.
