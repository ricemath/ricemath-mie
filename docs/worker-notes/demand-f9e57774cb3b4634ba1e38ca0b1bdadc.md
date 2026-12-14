Plan: fix perlcritic findings (complex regex, no /x) at line 28 in perl/t/lib/Replay.pm or related; run gate.
Split the complex regex in perl/t/22-pages.t into qr//xms parts (perlcritic fix). Regex still extracts pairs; full gate needs the native lib, not run here.
