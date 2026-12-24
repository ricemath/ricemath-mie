/* Generated glue between R and the RiceMath C library. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_mie.h"
#include "ricemath_mie_uncertain.h"

static SEXP finish(int32_t code, SEXP value, const rm_mie_error_detail *d) {
  SEXP r = PROTECT(allocVector(VECSXP, 4)), nm = PROTECT(allocVector(STRSXP, 4));
  const char *names[4] = {"code", "value", "field", "reason"};
  char field[33], reason[129];
  for (int i = 0; i < 4; i++) SET_STRING_ELT(nm, i, mkChar(names[i]));
  setAttrib(r, R_NamesSymbol, nm);
  memcpy(field, d->field, 32);
  field[32] = 0;
  memcpy(reason, d->reason, 128);
  reason[128] = 0;
  SET_VECTOR_ELT(r, 0, ScalarInteger(code));
  SET_VECTOR_ELT(r, 1, value);
  SET_VECTOR_ELT(r, 2, mkString(field));
  SET_VECTOR_ELT(r, 3, mkString(reason));
  UNPROTECT(2);
  return r;
}

static rm_mie_complex cplx(SEXP s) {
  rm_mie_complex z = {NA_REAL, NA_REAL};
  if (TYPEOF(s) == CPLXSXP && XLENGTH(s) == 1) {
    z.re = COMPLEX(s)[0].r;
    z.im = COMPLEX(s)[0].i;
  }
  return z;
}

static double num(SEXP s) { return (TYPEOF(s) == REALSXP && XLENGTH(s) >= 1) ? REAL(s)[0] : NA_REAL; }

static SEXP mkcplx(const rm_mie_complex *z) {
  SEXP v = PROTECT(allocVector(CPLXSXP, 1));
  COMPLEX(v)[0].r = z->re;
  COMPLEX(v)[0].i = z->im;
  UNPROTECT(1);
  return v;
}

static rm_mie_complex *work_for(double x, size_t *len) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  *len = 0;
  if (rm_mie_work_len(x, len, &d) != 0) *len = 0;
  return (rm_mie_complex *) R_alloc(*len + 1, sizeof(rm_mie_complex));
}

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_mie_error_detail *);
static const struct { const char *name; prop_fn fn; int nin, nout; } props[] = {
  {"anomalous_diffraction_q_ext", rm_mie_anomalous_diffraction_q_ext_propagate, 3, 1},
  {"anomalous_diffraction_q_abs", rm_mie_anomalous_diffraction_q_abs_propagate, 3, 1},
  {"rayleigh_phase", rm_mie_rayleigh_phase_propagate, 1, 1},
  {"henyey_greenstein_phase", rm_mie_henyey_greenstein_phase_propagate, 2, 1},
  {"henyey_greenstein_sample", rm_mie_henyey_greenstein_sample_propagate, 2, 1},
  {"rayleigh_phase_sample", rm_mie_rayleigh_phase_sample_propagate, 1, 1},
  {"size_parameter", rm_mie_size_parameter_propagate, 3, 1},
  {"relative_index", rm_mie_relative_index_propagate, 3, 2},
  {"cross_section", rm_mie_cross_section_propagate, 2, 1},
  {"radius_from_size_parameter", rm_mie_radius_from_size_parameter_propagate, 3, 1},
  {"wavelength_from_size_parameter", rm_mie_wavelength_from_size_parameter_propagate, 3, 1},
  {"efficiency_from_cross_section", rm_mie_efficiency_from_cross_section_propagate, 2, 1},
  {"mass_extinction_coefficient", rm_mie_mass_extinction_coefficient_propagate, 3, 1},
  {"rayleigh_q_sca", rm_mie_rayleigh_q_sca_propagate, 3, 1},
  {"rayleigh_q_abs", rm_mie_rayleigh_q_abs_propagate, 3, 1},
  {"rayleigh_q_ext", rm_mie_rayleigh_q_ext_propagate, 3, 1},
  {"rayleigh_q_back", rm_mie_rayleigh_q_back_propagate, 3, 1},
  {"rayleigh_q_ext_second_order", rm_mie_rayleigh_q_ext_second_order_propagate, 3, 1},
};

/* Run the C propagation of the named function; the inputs are doubles, the correlation may be NULL (R NULL). */
static SEXP rmr_propagate(SEXP name_, SEXP vals_, SEXP sds_, SEXP corr_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  const char *name = CHAR(STRING_ELT(name_, 0));
  for (size_t k = 0; k < sizeof props / sizeof props[0]; k++) {
    if (strcmp(props[k].name, name) != 0) continue;
    int nin = props[k].nin, nout = props[k].nout;
    if (XLENGTH(vals_) != nin || XLENGTH(sds_) != nin) break;
    double val[2] = {0, 0}, sd[2] = {0, 0}, grad[8] = {0};
    int32_t note[2] = {0, 0};
    const double *corr = (TYPEOF(corr_) == REALSXP && XLENGTH(corr_) == (R_xlen_t) nin * nin) ? REAL(corr_) : NULL;
    int32_t c = props[k].fn(REAL(vals_), REAL(sds_), corr, val, sd, note, grad, &d);
    SEXP v = R_NilValue;
    int np = 0;
    if (c == 0) {
      const char *keys[5] = {"value", "std_dev", "note", "grad", "text"};
      v = PROTECT(allocVector(VECSXP, 5)); np++;
      SEXP nm = PROTECT(allocVector(STRSXP, 5)); np++;
      for (int i = 0; i < 5; i++) SET_STRING_ELT(nm, i, mkChar(keys[i]));
      setAttrib(v, R_NamesSymbol, nm);
      SEXP a = allocVector(REALSXP, nout); SET_VECTOR_ELT(v, 0, a);
      SEXP s2 = allocVector(REALSXP, nout); SET_VECTOR_ELT(v, 1, s2);
      SEXP b = allocVector(INTSXP, nout); SET_VECTOR_ELT(v, 2, b);
      SEXP g = allocVector(REALSXP, nout * nin); SET_VECTOR_ELT(v, 3, g);
      SEXP t = allocVector(STRSXP, nout); SET_VECTOR_ELT(v, 4, t);
      for (int i = 0; i < nout; i++) {
        REAL(a)[i] = val[i];
        REAL(s2)[i] = sd[i];
        INTEGER(b)[i] = note[i];
        const char *txt = rm_mie_note_text(note[i]);
        SET_STRING_ELT(t, i, mkChar(txt ? txt : ""));
      }
      for (int i = 0; i < nout * nin; i++) REAL(g)[i] = grad[i];
    }
    SEXP r = finish(c, v, &d);
    UNPROTECT(np);
    return r;
  }
  d.field[0] = 0;
  return finish(1, R_NilValue, &d);
}

static SEXP rmr_terms(SEXP x_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t o = 0;
  int32_t c = rm_mie_terms(num(x_), &o, &d);
  return finish(c, c == 0 ? ScalarReal((double) o) : R_NilValue, &d);
}

static SEXP rmr_work_len(SEXP x_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t o = 0;
  int32_t c = rm_mie_work_len(num(x_), &o, &d);
  return finish(c, c == 0 ? ScalarReal((double) o) : R_NilValue, &d);
}

static SEXP rmr_coefficients(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t n = 0, cap = 0;
  if (rm_mie_terms(num(x_), &cap, &d) != 0) return finish(d.code, R_NilValue, &d);
  rm_mie_complex *a = (rm_mie_complex *) R_alloc(cap + 1, sizeof(rm_mie_complex));
  rm_mie_complex *b = (rm_mie_complex *) R_alloc(cap + 1, sizeof(rm_mie_complex));
  int32_t c = rm_mie_coefficients(num(x_), cplx(m_), a, cap, b, cap, &n, &d);
  if (c != 0) return finish(c, R_NilValue, &d);
  SEXP va = PROTECT(allocVector(CPLXSXP, (R_xlen_t) n));
  SEXP vb = PROTECT(allocVector(CPLXSXP, (R_xlen_t) n));
  for (size_t i = 0; i < n; i++) {
    COMPLEX(va)[i].r = a[i].re;
    COMPLEX(va)[i].i = a[i].im;
    COMPLEX(vb)[i].r = b[i].re;
    COMPLEX(vb)[i].i = b[i].im;
  }
  SEXP v = PROTECT(allocVector(VECSXP, 2));
  SET_VECTOR_ELT(v, 0, va);
  SET_VECTOR_ELT(v, 1, vb);
  SEXP r = finish(0, v, &d);
  UNPROTECT(3);
  return r;
}

static SEXP rmr_size_parameter(SEXP radius_, SEXP wavelength_, SEXP n_medium_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_size_parameter(num(radius_), num(wavelength_), num(n_medium_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_relative_index(SEXP m_, SEXP n_medium_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  rm_mie_complex o = {0.0, 0.0};
  int32_t c = rm_mie_relative_index(cplx(m_), num(n_medium_), &o, &d);
  return finish(c, c == 0 ? mkcplx(&o) : R_NilValue, &d);
}

static SEXP rmr_cross_section(SEXP q_, SEXP radius_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_cross_section(num(q_), num(radius_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_q_sca(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_q_sca(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_q_abs(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_q_abs(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_q_ext(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_q_ext(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_q_ext(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_ext(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_q_sca(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_sca(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_q_abs(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_abs(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_asymmetry(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_asymmetry(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_q_pr(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_pr(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_q_back(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_back(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_amplitude_s1(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  rm_mie_complex o = {0.0, 0.0};
  int32_t c = rm_mie_amplitude_s1(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? mkcplx(&o) : R_NilValue, &d);
}

static SEXP rmr_amplitude_s2(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  rm_mie_complex o = {0.0, 0.0};
  int32_t c = rm_mie_amplitude_s2(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? mkcplx(&o) : R_NilValue, &d);
}

static SEXP rmr_mueller_s11(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_mueller_s11(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mueller_s12(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_mueller_s12(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mueller_s33(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_mueller_s33(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mueller_s34(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_mueller_s34(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_phase_function(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_phase_function(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_linear_polarization(SEXP x_, SEXP m_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_linear_polarization(num(x_), cplx(m_), num(mu_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_internal_coefficients(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t n = 0, cap = 0;
  if (rm_mie_terms(num(x_), &cap, &d) != 0) return finish(d.code, R_NilValue, &d);
  rm_mie_complex *a = (rm_mie_complex *) R_alloc(cap + 1, sizeof(rm_mie_complex));
  rm_mie_complex *b = (rm_mie_complex *) R_alloc(cap + 1, sizeof(rm_mie_complex));
  int32_t c = rm_mie_internal_coefficients(num(x_), cplx(m_), a, cap, b, cap, &n, &d);
  if (c != 0) return finish(c, R_NilValue, &d);
  SEXP va = PROTECT(allocVector(CPLXSXP, (R_xlen_t) n));
  SEXP vb = PROTECT(allocVector(CPLXSXP, (R_xlen_t) n));
  for (size_t i = 0; i < n; i++) {
    COMPLEX(va)[i].r = a[i].re;
    COMPLEX(va)[i].i = a[i].im;
    COMPLEX(vb)[i].r = b[i].re;
    COMPLEX(vb)[i].i = b[i].im;
  }
  SEXP v = PROTECT(allocVector(VECSXP, 2));
  SET_VECTOR_ELT(v, 0, va);
  SET_VECTOR_ELT(v, 1, vb);
  SEXP r = finish(0, v, &d);
  UNPROTECT(3);
  return r;
}

static SEXP rmr_forward_amplitude(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  rm_mie_complex o = {0.0, 0.0};
  int32_t c = rm_mie_forward_amplitude(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? mkcplx(&o) : R_NilValue, &d);
}

static SEXP rmr_back_amplitude(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  rm_mie_complex o = {0.0, 0.0};
  int32_t c = rm_mie_back_amplitude(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? mkcplx(&o) : R_NilValue, &d);
}

static SEXP rmr_q_ext_optical_theorem(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_q_ext_optical_theorem(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_lidar_ratio(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_lidar_ratio(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_single_scattering_albedo(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  rm_mie_complex *w = work_for(num(x_), &wl);
  double o = 0.0;
  int32_t c = rm_mie_single_scattering_albedo(num(x_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_anomalous_diffraction_q_ext(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_anomalous_diffraction_q_ext(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_anomalous_diffraction_q_abs(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_anomalous_diffraction_q_abs(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mean_q_ext(SEXP xs_, SEXP weights_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  double mx = 0.0;
  for (R_xlen_t i = 0; i < XLENGTH(xs_); i++) if (REAL(xs_)[i] > mx) mx = REAL(xs_)[i];
  rm_mie_complex *w = work_for(mx, &wl);
  double o = 0.0;
  int32_t c = rm_mie_mean_q_ext(REAL(xs_), (size_t) XLENGTH(xs_), REAL(weights_), (size_t) XLENGTH(weights_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mean_q_sca(SEXP xs_, SEXP weights_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  double mx = 0.0;
  for (R_xlen_t i = 0; i < XLENGTH(xs_); i++) if (REAL(xs_)[i] > mx) mx = REAL(xs_)[i];
  rm_mie_complex *w = work_for(mx, &wl);
  double o = 0.0;
  int32_t c = rm_mie_mean_q_sca(REAL(xs_), (size_t) XLENGTH(xs_), REAL(weights_), (size_t) XLENGTH(weights_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mean_q_abs(SEXP xs_, SEXP weights_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  size_t wl = 0;
  double mx = 0.0;
  for (R_xlen_t i = 0; i < XLENGTH(xs_); i++) if (REAL(xs_)[i] > mx) mx = REAL(xs_)[i];
  rm_mie_complex *w = work_for(mx, &wl);
  double o = 0.0;
  int32_t c = rm_mie_mean_q_abs(REAL(xs_), (size_t) XLENGTH(xs_), REAL(weights_), (size_t) XLENGTH(weights_), cplx(m_), w, wl, &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_henyey_greenstein_phase(SEXP g_, SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_henyey_greenstein_phase(num(g_), num(mu_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_henyey_greenstein_sample(SEXP g_, SEXP u_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_henyey_greenstein_sample(num(g_), num(u_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_phase(SEXP mu_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_phase(num(mu_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_phase_sample(SEXP u_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_phase_sample(num(u_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_radius_from_size_parameter(SEXP x_, SEXP wavelength_, SEXP n_medium_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_radius_from_size_parameter(num(x_), num(wavelength_), num(n_medium_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_wavelength_from_size_parameter(SEXP x_, SEXP radius_, SEXP n_medium_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_wavelength_from_size_parameter(num(x_), num(radius_), num(n_medium_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_efficiency_from_cross_section(SEXP c_, SEXP radius_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_efficiency_from_cross_section(num(c_), num(radius_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_mass_extinction_coefficient(SEXP q_ext_, SEXP radius_, SEXP density_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_mass_extinction_coefficient(num(q_ext_), num(radius_), num(density_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_q_back(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_q_back(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_rayleigh_q_ext_second_order(SEXP x_, SEXP m_) {
  rm_mie_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0.0;
  int32_t c = rm_mie_rayleigh_q_ext_second_order(num(x_), cplx(m_), &o, &d);
  return finish(c, c == 0 ? ScalarReal(o) : R_NilValue, &d);
}

static SEXP rmr_version(void) { return mkString(rm_mie_version()); }

static const R_CallMethodDef calls[] = {
  {"rmr_terms", (DL_FUNC) &rmr_terms, 1},
  {"rmr_work_len", (DL_FUNC) &rmr_work_len, 1},
  {"rmr_coefficients", (DL_FUNC) &rmr_coefficients, 2},
  {"rmr_size_parameter", (DL_FUNC) &rmr_size_parameter, 3},
  {"rmr_relative_index", (DL_FUNC) &rmr_relative_index, 2},
  {"rmr_cross_section", (DL_FUNC) &rmr_cross_section, 2},
  {"rmr_rayleigh_q_sca", (DL_FUNC) &rmr_rayleigh_q_sca, 2},
  {"rmr_rayleigh_q_abs", (DL_FUNC) &rmr_rayleigh_q_abs, 2},
  {"rmr_rayleigh_q_ext", (DL_FUNC) &rmr_rayleigh_q_ext, 2},
  {"rmr_q_ext", (DL_FUNC) &rmr_q_ext, 2},
  {"rmr_q_sca", (DL_FUNC) &rmr_q_sca, 2},
  {"rmr_q_abs", (DL_FUNC) &rmr_q_abs, 2},
  {"rmr_asymmetry", (DL_FUNC) &rmr_asymmetry, 2},
  {"rmr_q_pr", (DL_FUNC) &rmr_q_pr, 2},
  {"rmr_q_back", (DL_FUNC) &rmr_q_back, 2},
  {"rmr_amplitude_s1", (DL_FUNC) &rmr_amplitude_s1, 3},
  {"rmr_amplitude_s2", (DL_FUNC) &rmr_amplitude_s2, 3},
  {"rmr_mueller_s11", (DL_FUNC) &rmr_mueller_s11, 3},
  {"rmr_mueller_s12", (DL_FUNC) &rmr_mueller_s12, 3},
  {"rmr_mueller_s33", (DL_FUNC) &rmr_mueller_s33, 3},
  {"rmr_mueller_s34", (DL_FUNC) &rmr_mueller_s34, 3},
  {"rmr_phase_function", (DL_FUNC) &rmr_phase_function, 3},
  {"rmr_linear_polarization", (DL_FUNC) &rmr_linear_polarization, 3},
  {"rmr_internal_coefficients", (DL_FUNC) &rmr_internal_coefficients, 2},
  {"rmr_forward_amplitude", (DL_FUNC) &rmr_forward_amplitude, 2},
  {"rmr_back_amplitude", (DL_FUNC) &rmr_back_amplitude, 2},
  {"rmr_q_ext_optical_theorem", (DL_FUNC) &rmr_q_ext_optical_theorem, 2},
  {"rmr_lidar_ratio", (DL_FUNC) &rmr_lidar_ratio, 2},
  {"rmr_single_scattering_albedo", (DL_FUNC) &rmr_single_scattering_albedo, 2},
  {"rmr_anomalous_diffraction_q_ext", (DL_FUNC) &rmr_anomalous_diffraction_q_ext, 2},
  {"rmr_anomalous_diffraction_q_abs", (DL_FUNC) &rmr_anomalous_diffraction_q_abs, 2},
  {"rmr_mean_q_ext", (DL_FUNC) &rmr_mean_q_ext, 3},
  {"rmr_mean_q_sca", (DL_FUNC) &rmr_mean_q_sca, 3},
  {"rmr_mean_q_abs", (DL_FUNC) &rmr_mean_q_abs, 3},
  {"rmr_henyey_greenstein_phase", (DL_FUNC) &rmr_henyey_greenstein_phase, 2},
  {"rmr_henyey_greenstein_sample", (DL_FUNC) &rmr_henyey_greenstein_sample, 2},
  {"rmr_rayleigh_phase", (DL_FUNC) &rmr_rayleigh_phase, 1},
  {"rmr_rayleigh_phase_sample", (DL_FUNC) &rmr_rayleigh_phase_sample, 1},
  {"rmr_radius_from_size_parameter", (DL_FUNC) &rmr_radius_from_size_parameter, 3},
  {"rmr_wavelength_from_size_parameter", (DL_FUNC) &rmr_wavelength_from_size_parameter, 3},
  {"rmr_efficiency_from_cross_section", (DL_FUNC) &rmr_efficiency_from_cross_section, 2},
  {"rmr_mass_extinction_coefficient", (DL_FUNC) &rmr_mass_extinction_coefficient, 3},
  {"rmr_rayleigh_q_back", (DL_FUNC) &rmr_rayleigh_q_back, 2},
  {"rmr_rayleigh_q_ext_second_order", (DL_FUNC) &rmr_rayleigh_q_ext_second_order, 2},
  {"rmr_propagate", (DL_FUNC) &rmr_propagate, 4},
  {"rmr_version", (DL_FUNC) &rmr_version, 0},
  {NULL, NULL, 0}
};

void R_init_ricemath(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
