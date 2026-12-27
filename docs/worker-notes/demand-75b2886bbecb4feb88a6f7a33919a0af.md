Worker notes: MIE-PERL-LICENCE-FILE-HAS-THE-APACHE-TEXT

- perl/LICENSE already holds the full Apache text and perl/t/23-licence.t already exists (earlier commits on this branch).
- Retained review findings are perlcritic findings on perl/t/23-licence.t: die instead of croak (lines 15, 17) and a regex without /x (line 25).
- Plan: fix only perl/t/23-licence.t for those findings, keep its checks, run prove on it and perlcritic and perltidy on it. No full gate run (time limit).
- Last line: finished the perlcritic fix; running the focused checks next.
