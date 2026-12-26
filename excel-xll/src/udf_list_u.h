#ifndef TYPE_UXM
#define TYPE_UXM "QBQBQ$"
#define ARGS_UXM "x,m,u_x,u_m"
#define TYPE_UREL "QQBQB$"
#define ARGS_UREL "m,n_medium,u_m,u_n_medium"
#define TYPE_U1 "QBB$"
#define ARGS_U1 "first,u_first"
#define TYPE_U2 "QBBBB$"
#define ARGS_U2 "first,second,u_first,u_second"
#define TYPE_U3 "QBBBBBB$"
#define ARGS_U3 "first,second,third,u_first,u_second,u_third"
#endif
/* One row per function with a standard deviation: the name is the plain name with _U at the end. */
UDFU(anomalous_diffraction_q_ext, ANOMALOUS_DIFFRACTION_Q_EXT, UXM, "Anomalous diffraction q ext with std_dev: row value, std_dev, note.")
UDFU(anomalous_diffraction_q_abs, ANOMALOUS_DIFFRACTION_Q_ABS, UXM, "Anomalous diffraction q abs with std_dev: row value, std_dev, note.")
UDFU(rayleigh_q_sca, RAYLEIGH_Q_SCA, UXM, "Rayleigh q sca with std_dev: row value, std_dev, note.")
UDFU(rayleigh_q_abs, RAYLEIGH_Q_ABS, UXM, "Rayleigh q abs with std_dev: row value, std_dev, note.")
UDFU(rayleigh_q_ext, RAYLEIGH_Q_EXT, UXM, "Rayleigh q ext with std_dev: row value, std_dev, note.")
UDFU(rayleigh_q_back, RAYLEIGH_Q_BACK, UXM, "Rayleigh q back with std_dev: row value, std_dev, note.")
UDFU(rayleigh_q_ext_second_order, RAYLEIGH_Q_EXT_SECOND_ORDER, UXM, "Rayleigh q ext second order with std_dev: row value, std_dev, note.")
UDFU(henyey_greenstein_phase, HENYEY_GREENSTEIN_PHASE, U2, "Henyey greenstein phase with std_dev: row value, std_dev, note.")
UDFU(henyey_greenstein_sample, HENYEY_GREENSTEIN_SAMPLE, U2, "Henyey greenstein sample with std_dev: row value, std_dev, note.")
UDFU(cross_section, CROSS_SECTION, U2, "Cross section with std_dev: row value, std_dev, note.")
UDFU(efficiency_from_cross_section, EFFICIENCY_FROM_CROSS_SECTION, U2, "Efficiency from cross section with std_dev: row value, std_dev, note.")
UDFU(rayleigh_phase, RAYLEIGH_PHASE, U1, "Rayleigh phase with std_dev: row value, std_dev, note.")
UDFU(rayleigh_phase_sample, RAYLEIGH_PHASE_SAMPLE, U1, "Rayleigh phase sample with std_dev: row value, std_dev, note.")
UDFU(size_parameter, SIZE_PARAMETER, U3, "Size parameter with std_dev: row value, std_dev, note.")
UDFU(radius_from_size_parameter, RADIUS_FROM_SIZE_PARAMETER, U3, "Radius from size parameter with std_dev: row value, std_dev, note.")
UDFU(wavelength_from_size_parameter, WAVELENGTH_FROM_SIZE_PARAMETER, U3, "Wavelength from size parameter with std_dev: row value, std_dev, note.")
UDFU(mass_extinction_coefficient, MASS_EXTINCTION_COEFFICIENT, U3, "Mass extinction coefficient with std_dev: row value, std_dev, note.")
UDFU(relative_index, RELATIVE_INDEX, UREL, "Relative index with std_dev: rows re and im, each value, std_dev, note.")
