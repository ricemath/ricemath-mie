*> The optional uncertainty calls of capi/include/ricemath_mie_uncertain.h (the -U entries).
*> Plain usage does not need this copybook. To propagate: fill RMU-V (the measured inputs, in the
*> plain argument order), RMU-S (their standard deviations) and optionally RMU-R (an n x n
*> correlation, row-major; pass NO-PTR BY VALUE for identity), then
*>   CALL STATIC "rm_mie_<name>_propagate" USING RMU-V(1) RMU-S(1) RMU-R(1)
*>        RMU-OUT-V(1) RMU-OUT-S(1) RMU-OUT-NOTE(1) RMU-GRAD(1) DET RETURNING RC
*> or CALL RM-<NAME>-U USING the same arguments (the -U entry holds the C name).
*> libcob limits a dynamic CALL name to 31 characters: for a longer C name use CALL STATIC with the literal and compile with -fstatic-call.
*> Pass each array as its first element, by reference.
*> Outputs are written only on status 0. ALWAYS read the note fields, even after status 0.
78  RM-MIE-BAD-STD-DEV VALUE 6.
78  RM-MIE-BAD-CORRELATION VALUE 7.
78  RM-MIE-UNAVAILABLE VALUE 8.
78  RM-MIE-NOTE-NEAR-LIMIT VALUE 1.
78  RM-MIE-NOTE-UNAVAILABLE VALUE 2.
*> Inputs, standard deviations, correlation: up to 3 inputs. Outputs: up to 2.
01  RMU-V COMP-2 OCCURS 3.
01  RMU-S COMP-2 OCCURS 3.
01  RMU-R COMP-2 OCCURS 9.
01  RMU-OUT-V COMP-2 OCCURS 2.
01  RMU-OUT-S COMP-2 OCCURS 2.
*> Per-output note fields. RMU-NOTE-KIND is 0, 1 (near limit) or 2 (unavailable);
*> RMU-NOTE-INPUT is the one-based input that causes it (0 for none). Raw value: RMU-OUT-NOTE.
01  RMU-OUT-NOTE PIC S9(9) COMP-5 OCCURS 2.
01  RMU-GRAD COMP-2 OCCURS 6.
01  RMU-NOTE-KIND PIC 9(9) COMP-5 OCCURS 2.
01  RMU-NOTE-INPUT PIC 9(9) COMP-5 OCCURS 2.
*> The note text call (rm_mie_note_text) gives a static C string: read it through a pointer:
*>   SET ADDRESS OF RMU-NOTE-TEXT TO RMU-NOTE-PTR, then count characters before LOW-VALUE.
01  RMU-NOTE-PTR USAGE POINTER.
01  RMU-NOTE-LEN PIC 9(3).
01  RMU-NOTE-TEXT PIC X(200) BASED.
*> The -U entries: the NUL-ended C name of each propagate function.
01  RM-ANOMALOUS-DIFFRACTION-Q-ABS-U PIC X(45) VALUE "rm_mie_anomalous_diffraction_q_abs_propagate" & X"00".
01  RM-ANOMALOUS-DIFFRACTION-Q-EXT-U PIC X(45) VALUE "rm_mie_anomalous_diffraction_q_ext_propagate" & X"00".
01  RM-CROSS-SECTION-U PIC X(31) VALUE "rm_mie_cross_section_propagate" & X"00".
01  RM-EFFICIENCY-FROM-CROSS-SECTION-U PIC X(47) VALUE "rm_mie_efficiency_from_cross_section_propagate" & X"00".
01  RM-HENYEY-GREENSTEIN-PHASE-U PIC X(41) VALUE "rm_mie_henyey_greenstein_phase_propagate" & X"00".
01  RM-HENYEY-GREENSTEIN-SAMPLE-U PIC X(42) VALUE "rm_mie_henyey_greenstein_sample_propagate" & X"00".
01  RM-MASS-EXTINCTION-COEFFICIENT-U PIC X(45) VALUE "rm_mie_mass_extinction_coefficient_propagate" & X"00".
01  RM-RADIUS-FROM-SIZE-PARAMETER-U PIC X(44) VALUE "rm_mie_radius_from_size_parameter_propagate" & X"00".
01  RM-RAYLEIGH-PHASE-U PIC X(32) VALUE "rm_mie_rayleigh_phase_propagate" & X"00".
01  RM-RAYLEIGH-PHASE-SAMPLE-U PIC X(39) VALUE "rm_mie_rayleigh_phase_sample_propagate" & X"00".
01  RM-RAYLEIGH-Q-ABS-U PIC X(32) VALUE "rm_mie_rayleigh_q_abs_propagate" & X"00".
01  RM-RAYLEIGH-Q-BACK-U PIC X(33) VALUE "rm_mie_rayleigh_q_back_propagate" & X"00".
01  RM-RAYLEIGH-Q-EXT-U PIC X(32) VALUE "rm_mie_rayleigh_q_ext_propagate" & X"00".
01  RM-RAYLEIGH-Q-EXT-SECOND-ORDER-U PIC X(45) VALUE "rm_mie_rayleigh_q_ext_second_order_propagate" & X"00".
01  RM-RAYLEIGH-Q-SCA-U PIC X(32) VALUE "rm_mie_rayleigh_q_sca_propagate" & X"00".
01  RM-RELATIVE-INDEX-U PIC X(32) VALUE "rm_mie_relative_index_propagate" & X"00".
01  RM-SIZE-PARAMETER-U PIC X(32) VALUE "rm_mie_size_parameter_propagate" & X"00".
01  RM-WAVELENGTH-FROM-SIZE-PARAMETER-U PIC X(48) VALUE "rm_mie_wavelength_from_size_parameter_propagate" & X"00".
