# Uncertain numbers: an S3 object of class "uncertain" may replace a plain scalar argument.
# The package uses only the class name, the accessors `nominal()` and `std_dev()`, the optional
# `covariance()` and the caller's own arithmetic operators. A plain call never reaches this file.

#' Accessors for an uncertain object; the caller's class supplies the methods.
#' @param x An object of class "uncertain" or a plain number.
#' @export
nominal <- function(x) UseMethod("nominal")
#' @export
nominal.default <- function(x) x

#' @rdname nominal
#' @export
std_dev <- function(x) UseMethod("std_dev")
#' @export
std_dev.default <- function(x) 0

#' Covariance of two uncertain objects; NULL means "not known" (independent).
#' @param a,b Uncertain objects.
#' @export
covariance <- function(a, b) UseMethod("covariance")
#' @export
covariance.default <- function(a, b) NULL

.rm_names <- list(
  size_parameter = c("radius", "wavelength", "n_medium"),
  relative_index = c("m_re", "m_im", "n_medium"),
  cross_section = c("q", "radius"),
  radius_from_size_parameter = c("x", "wavelength", "n_medium"),
  wavelength_from_size_parameter = c("x", "radius", "n_medium"),
  efficiency_from_cross_section = c("c", "radius"),
  mass_extinction_coefficient = c("q_ext", "radius", "density"),
  rayleigh_phase = "mu", rayleigh_phase_sample = "u",
  henyey_greenstein_phase = c("g", "mu"), henyey_greenstein_sample = c("g", "u"),
  rayleigh_q_sca = c("x", "m_re", "m_im"), rayleigh_q_abs = c("x", "m_re", "m_im"),
  rayleigh_q_ext = c("x", "m_re", "m_im"), rayleigh_q_back = c("x", "m_re", "m_im"),
  rayleigh_q_ext_second_order = c("x", "m_re", "m_im"),
  anomalous_diffraction_q_ext = c("x", "m_re", "m_im"),
  anomalous_diffraction_q_abs = c("x", "m_re", "m_im")
)

.rm_is_unc <- function(x) inherits(x, "uncertain")

.rm_type_error <- function(msg) {
  stop(structure(class = c("ricemath_type_error", "error", "condition"),
                 list(message = msg, call = NULL)))
}

# Batch functions take plain vectors only.
.rm_plain_only <- function(fname, ...) {
  args <- list(...)
  for (nm in names(args)) {
    a <- args[[nm]]
    if (.rm_is_unc(a) || (is.list(a) && any(vapply(a, .rm_is_unc, NA)))) {
      .rm_type_error(paste0(fname, ": ", nm, " must be a plain numeric vector; uncertain elements are not accepted"))
    }
  }
  invisible(NULL)
}

.rm_unc <- function(fname, plain, args) {
  argnames <- names(args)
  flat <- numeric(); sds <- numeric(); slots <- integer(); measured <- list()
  nominals <- list()
  for (k in seq_along(args)) {
    a <- args[[k]]
    isu <- .rm_is_unc(a)
    nom <- if (isu) nominal(a) else a
    if (isu && length(nom) != 1L) {
      .rm_type_error(paste0(fname, ": ", argnames[k], " must be a scalar; uncertain arrays are not accepted"))
    }
    if (identical(argnames[k], "m")) nom <- as.complex(nom)
    sd <- if (isu) as.double(std_dev(a)) else 0
    nominals[[k]] <- nom
    if (isu) {
      measured[[length(measured) + 1L]] <- a
      slots <- c(slots, length(flat) + 1L)
    }
    if (is.complex(nom)) {
      flat <- c(flat, Re(nom), Im(nom))
      sds <- c(sds, sd, 0)
    } else {
      flat <- c(flat, as.double(nom))
      sds <- c(sds, sd)
    }
  }
  names(nominals) <- argnames
  result <- do.call(plain, nominals)  # the plain call names an invalid nominal input
  n <- length(flat)
  corr <- NULL
  if (length(measured) > 1L) {
    corr <- diag(n)
    for (i in seq_along(measured)) for (j in seq_along(measured)) {
      si <- slots[i]
      sj <- slots[j]
      if (si != sj && sds[si] > 0 && sds[sj] > 0) {
        cv <- covariance(measured[[i]], measured[[j]])
        if (!is.null(cv)) corr[si, sj] <- max(-1, min(1, as.double(cv) / (sds[si] * sds[sj])))
      }
    }
    corr <- as.double(t(corr))
  }
  res <- .Call(C_rmr_propagate, fname, flat, sds, corr)
  out <- .rm_finish(res)
  cin <- .rm_names[[fname]]
  complex_out <- identical(fname, "relative_index")
  parts <- if (complex_out) list(Re(result), Im(result)) else list(result)
  labels <- if (complex_out) c("real", "imag") else fname
  fields <- vector("list", length(parts))
  unavailable <- character()
  for (k in seq_along(parts)) {
    note <- out$note[k]
    kind <- bitwAnd(note, 255L)
    pos <- note %/% 256L
    grads <- out$grad[(k - 1L) * n + slots]
    if (kind == 2L || !all(is.finite(grads))) {
      unavailable[labels[k]] <- if (nzchar(out$text[k])) out$text[k] else "unavailable"
      next
    }
    if (kind == 1L) {
      who <- if (pos >= 1L && pos <= length(cin)) cin[pos] else "an input"
      if (startsWith(who, "m_")) who <- "m"
      warning(structure(class = c("ricemath_near_limit", "warning", "condition"),
                        list(message = paste0("near_limit: ", who), call = NULL, input = who)))
    }
    total <- parts[[k]]
    for (i in seq_along(measured)) {
      total <- total + grads[i] * (measured[[i]] - nominal(measured[[i]]))
    }
    fields[[k]] <- total
  }
  if (length(unavailable) == length(parts)) {
    stop(structure(class = c("ricemath_unavailable", "ricemath_mie_error", "error", "condition"),
                   list(message = paste0("unavailable (", fname, "): every output is unavailable"),
                        call = NULL, status = 8L, kind = "unavailable", field = fname,
                        reason = "every output is unavailable")))
  }
  if (complex_out) {
    structure(list(real = fields[[1]], imag = fields[[2]], unavailable = unavailable),
              class = "ricemath_uncertain_complex")
  } else {
    fields[[1]]
  }
}

#' @export
print.ricemath_uncertain_complex <- function(x, ...) {
  cat("<uncertain complex>\n")
  cat("real: ")
  print(x$real)
  cat("imag: ")
  print(x$imag)
  if (length(x$unavailable)) cat("unavailable:", paste0(names(x$unavailable), " (", x$unavailable, ")"), "\n")
  invisible(x)
}
