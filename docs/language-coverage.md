# Which functions each language has

Each language folder has the functions of the C header, with the name rules of that language. Some
functions have another name, or cannot be in a language. The table below lists each of them with the
reason, so that you can read why a function is not there under the name that you look for. An empty
table would mean that every language has every function under the expected name. The check
`tools/check_language_functions.py` reads this table, the C header and each language folder.
Functions that are not written yet are in `tools/language_gaps.txt`; the other tasks write them.

| language | function | reason |
| --- | --- | --- |
| ada | anomalous_diffraction_q_abs | the name is Ricemath_Mie.Anomalous_Diffraction.Q_Abs |
| ada | anomalous_diffraction_q_ext | the name is Ricemath_Mie.Anomalous_Diffraction.Q_Ext |
| ada | rayleigh_q_abs | the name is Ricemath_Mie.Rayleigh.Q_Abs |
| ada | rayleigh_q_back | the name is Ricemath_Mie.Rayleigh.Q_Back |
| ada | rayleigh_q_ext | the name is Ricemath_Mie.Rayleigh.Q_Ext |
| ada | rayleigh_q_ext_second_order | the name is Ricemath_Mie.Rayleigh.Q_Ext_Second_Order |
| ada | rayleigh_q_sca | the name is Ricemath_Mie.Rayleigh.Q_Sca |
| cobol | version | the name is rm_mie_version; a COBOL program calls it with CALL STATIC and there is no wrapper file |
| excel-xll | version | the add-in has worksheet functions of numbers only; it has no function for the library version |
| ada | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
