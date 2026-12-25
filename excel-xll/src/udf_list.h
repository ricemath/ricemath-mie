UDF(terms, TERMS, COUNT, "Number of Mie series terms (dimensionless).")
UDF(work_len, WORK_LEN, COUNT, "Number of complex values required for series workspace (dimensionless).")
UDF(coefficients, COEFFICIENTS, COEFF, "External Mie coefficients: rows [a.re,a.im,b.re,b.im] (dimensionless).")
UDF(internal_coefficients, INTERNAL_COEFFICIENTS, COEFF, "Internal field coefficients: rows [c.re,c.im,d.re,d.im] (dimensionless).")
#ifndef TYPE_WS
#define TYPE_WS "QBQ$"
#define ARGS_WS "x,m"
#define TYPE_WC "QBQ$"
#define ARGS_WC "x,m"
#define TYPE_AS "QBQB$"
#define ARGS_AS "x,m,mu"
#define TYPE_AC "QBQB$"
#define ARGS_AC "x,m,mu"
#define TYPE_XM "QBQ$"
#define ARGS_XM "x,m"
#define TYPE_REL "QQB$"
#define ARGS_REL "m,n_medium"
#define TYPE_ONE "QB$"
#define ARGS_ONE "value"
#define TYPE_TWO "QBB$"
#define ARGS_TWO "first,second"
#define TYPE_THREE "QBBB$"
#define ARGS_THREE "first,second,third"
#define TYPE_MEAN "QQQQ$"
#define ARGS_MEAN "xs,weights,m"
#define TYPE_UONE "QBB$"
#define ARGS_UONE "value,value_sd"
#define TYPE_UTWO "QBBBB$"
#define ARGS_UTWO "first,first_sd,second,second_sd"
#define TYPE_UTHREE "QBBBBBB$"
#define ARGS_UTHREE "first,first_sd,second,second_sd,third,third_sd"
#define TYPE_UXM "QBBBBBB$"
#define ARGS_UXM "x,x_sd,m_re,m_re_sd,m_im,m_im_sd"
#define TYPE_UREL "QBBBBBB$"
#define ARGS_UREL "m_re,m_re_sd,m_im,m_im_sd,n_medium,n_medium_sd"
#endif
UDF(forward_amplitude, FORWARD_AMPLITUDE, WC, "Forward amplitude (dimensionless).")
UDF(back_amplitude, BACK_AMPLITUDE, WC, "Back amplitude (dimensionless).")
UDF(q_ext_optical_theorem, Q_EXT_OPTICAL_THEOREM, WS, "Q ext optical theorem (dimensionless).")
UDF(asymmetry, ASYMMETRY, WS, "Asymmetry (dimensionless).")
UDF(q_pr, Q_PR, WS, "Q pr (dimensionless).")
UDF(q_back, Q_BACK, WS, "Q back (dimensionless).")
UDF(lidar_ratio, LIDAR_RATIO, WS, "Lidar ratio (dimensionless).")
UDF(q_ext, Q_EXT, WS, "Q ext (dimensionless).")
UDF(q_sca, Q_SCA, WS, "Q sca (dimensionless).")
UDF(q_abs, Q_ABS, WS, "Q abs (dimensionless).")
UDF(single_scattering_albedo, SINGLE_SCATTERING_ALBEDO, WS, "Single scattering albedo (dimensionless).")
UDF(amplitude_s1, AMPLITUDE_S1, AC, "Amplitude s1 (dimensionless).")
UDF(amplitude_s2, AMPLITUDE_S2, AC, "Amplitude s2 (dimensionless).")
UDF(mueller_s11, MUELLER_S11, AS, "Mueller s11 (dimensionless).")
UDF(mueller_s12, MUELLER_S12, AS, "Mueller s12 (dimensionless).")
UDF(mueller_s33, MUELLER_S33, AS, "Mueller s33 (dimensionless).")
UDF(mueller_s34, MUELLER_S34, AS, "Mueller s34 (dimensionless).")
UDF(phase_function, PHASE_FUNCTION, AS, "Phase function (sr^-1).")
UDF(linear_polarization, LINEAR_POLARIZATION, AS, "Linear polarization (dimensionless).")
UDF(mean_q_ext, MEAN_Q_EXT, MEAN, "Mean q ext (dimensionless).")
UDF(mean_q_sca, MEAN_Q_SCA, MEAN, "Mean q sca (dimensionless).")
UDF(mean_q_abs, MEAN_Q_ABS, MEAN, "Mean q abs (dimensionless).")
UDF(anomalous_diffraction_q_ext, ANOMALOUS_DIFFRACTION_Q_EXT, XM, "Anomalous diffraction q ext (dimensionless).")
UDF(anomalous_diffraction_q_abs, ANOMALOUS_DIFFRACTION_Q_ABS, XM, "Anomalous diffraction q abs (dimensionless).")
UDF(rayleigh_q_sca, RAYLEIGH_Q_SCA, XM, "Rayleigh q sca (dimensionless).")
UDF(rayleigh_q_abs, RAYLEIGH_Q_ABS, XM, "Rayleigh q abs (dimensionless).")
UDF(rayleigh_q_ext, RAYLEIGH_Q_EXT, XM, "Rayleigh q ext (dimensionless).")
UDF(rayleigh_q_back, RAYLEIGH_Q_BACK, XM, "Rayleigh q back (dimensionless).")
UDF(rayleigh_q_ext_second_order, RAYLEIGH_Q_EXT_SECOND_ORDER, XM, "Rayleigh q ext second order (dimensionless).")
UDF(henyey_greenstein_phase, HENYEY_GREENSTEIN_PHASE, TWO, "Henyey greenstein phase (sr^-1).")
UDF(henyey_greenstein_sample, HENYEY_GREENSTEIN_SAMPLE, TWO, "Henyey greenstein sample (dimensionless).")
UDF(cross_section, CROSS_SECTION, TWO, "Cross section (radius unit squared).")
UDF(efficiency_from_cross_section, EFFICIENCY_FROM_CROSS_SECTION, TWO, "Efficiency from cross section (dimensionless).")
UDF(rayleigh_phase, RAYLEIGH_PHASE, ONE, "Rayleigh phase (sr^-1).")
UDF(rayleigh_phase_sample, RAYLEIGH_PHASE_SAMPLE, ONE, "Rayleigh phase sample (dimensionless).")
UDF(size_parameter, SIZE_PARAMETER, THREE, "Size parameter (dimensionless).")
UDF(radius_from_size_parameter, RADIUS_FROM_SIZE_PARAMETER, THREE, "Radius from size parameter (wavelength unit).")
UDF(wavelength_from_size_parameter, WAVELENGTH_FROM_SIZE_PARAMETER, THREE, "Wavelength from size parameter (radius unit).")
UDF(mass_extinction_coefficient, MASS_EXTINCTION_COEFFICIENT, THREE, "Mass extinction coefficient (area per mass; consistent radius and density units).")
UDF(relative_index, RELATIVE_INDEX, REL, "Relative index (dimensionless).")
UDF(anomalous_diffraction_q_ext_u, ANOMALOUS_DIFFRACTION_Q_EXT_U, UXM, "Anomalous diffraction q ext with uncertainty: value, std_dev, note.")
UDF(anomalous_diffraction_q_abs_u, ANOMALOUS_DIFFRACTION_Q_ABS_U, UXM, "Anomalous diffraction q abs with uncertainty: value, std_dev, note.")
UDF(henyey_greenstein_phase_u, HENYEY_GREENSTEIN_PHASE_U, UTWO, "Henyey greenstein phase with uncertainty: value, std_dev, note.")
UDF(henyey_greenstein_sample_u, HENYEY_GREENSTEIN_SAMPLE_U, UTWO, "Henyey greenstein sample with uncertainty: value, std_dev, note.")
UDF(rayleigh_phase_u, RAYLEIGH_PHASE_U, UONE, "Rayleigh phase with uncertainty: value, std_dev, note.")
UDF(rayleigh_phase_sample_u, RAYLEIGH_PHASE_SAMPLE_U, UONE, "Rayleigh phase sample with uncertainty: value, std_dev, note.")
UDF(size_parameter_u, SIZE_PARAMETER_U, UTHREE, "Size parameter with uncertainty: value, std_dev, note.")
UDF(relative_index_u, RELATIVE_INDEX_U, UREL, "Relative index with uncertainty: value, std_dev, note.")
UDF(cross_section_u, CROSS_SECTION_U, UTWO, "Cross section with uncertainty: value, std_dev, note.")
UDF(radius_from_size_parameter_u, RADIUS_FROM_SIZE_PARAMETER_U, UTHREE, "Radius from size parameter with uncertainty: value, std_dev, note.")
UDF(wavelength_from_size_parameter_u, WAVELENGTH_FROM_SIZE_PARAMETER_U, UTHREE, "Wavelength from size parameter with uncertainty: value, std_dev, note.")
UDF(efficiency_from_cross_section_u, EFFICIENCY_FROM_CROSS_SECTION_U, UTWO, "Efficiency from cross section with uncertainty: value, std_dev, note.")
UDF(mass_extinction_coefficient_u, MASS_EXTINCTION_COEFFICIENT_U, UTHREE, "Mass extinction coefficient with uncertainty: value, std_dev, note.")
UDF(rayleigh_q_sca_u, RAYLEIGH_Q_SCA_U, UXM, "Rayleigh q sca with uncertainty: value, std_dev, note.")
UDF(rayleigh_q_abs_u, RAYLEIGH_Q_ABS_U, UXM, "Rayleigh q abs with uncertainty: value, std_dev, note.")
UDF(rayleigh_q_ext_u, RAYLEIGH_Q_EXT_U, UXM, "Rayleigh q ext with uncertainty: value, std_dev, note.")
UDF(rayleigh_q_back_u, RAYLEIGH_Q_BACK_U, UXM, "Rayleigh q back with uncertainty: value, std_dev, note.")
UDF(rayleigh_q_ext_second_order_u, RAYLEIGH_Q_EXT_SECOND_ORDER_U, UXM, "Rayleigh q ext second order with uncertainty: value, std_dev, note.")
