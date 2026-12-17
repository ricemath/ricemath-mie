# Replay of the native results of the repository fixtures through the R package.
results <- Sys.getenv("RICEMATH_MIE_RESULTS")

one_double <- function(h) {
  readBin(as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L)),
          "double", endian = "big")
}
from_hex <- function(h) {
  vapply(strsplit(h, ",", fixed = TRUE)[[1]], one_double, 0, USE.NAMES = FALSE)
}
to_hex <- function(v) paste(vapply(as.double(v), function(d) {
  paste(sprintf("%02x", as.integer(writeBin(d, raw(), endian = "big"))), collapse = "")
}, ""), collapse = ",")

build_args <- function(fname, v) {
  switch(fname,
    amplitude_s1 = , amplitude_s2 = , linear_polarization = , mueller_s11 = ,
    mueller_s12 = , mueller_s33 = , mueller_s34 = , phase_function =
      list(v[1], complex(real = v[2], imaginary = v[3]), v[4]),
    asymmetry = , coefficients = , q_abs = , q_back = , q_ext = , q_pr = , q_sca = ,
    rayleigh_q_abs = , rayleigh_q_ext = , rayleigh_q_sca =
      list(v[1], complex(real = v[2], imaginary = v[3])),
    relative_index = list(complex(real = v[1], imaginary = v[2]), v[3]),
    as.list(v))
}

flat <- function(row, got) {
  if (row$function_name == "coefficients") {
    sel <- strsplit(row$selection, ":")[[1]]
    n <- as.integer(sel[1])
    z <- got[[if (sel[2] == "a") 1L else 2L]][n]
    return(c(length(got[[1]]), Re(z), Im(z)))
  }
  if (is.complex(got)) c(Re(got), Im(got)) else got
}

test_that("every fixture row gives the same status and the same bits as the C library", {
  skip_if(!nzchar(results), "RICEMATH_MIE_RESULTS is not set")
  lines <- readLines(results)
  end <- lines[length(lines)]
  expect_match(end, "^END [0-9]+$")
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  rows <- Filter(function(f) f[2] == "f64", rows)
  expect_gt(length(rows), 5000)
  bad <- character()
  seen <- character()
  for (f in rows) {
    row <- list(function_name = f[3], location = f[4], args = f[5], selection = f[6],
                code = as.integer(f[7]), expected = f[8], field = f[9])
    seen <- union(seen, row$function_name)
    args <- build_args(row$function_name, from_hex(row$args))
    fn <- get(row$function_name, envir = asNamespace("ricemath"))
    got <- tryCatch(do.call(fn, args), ricemath_mie_error = function(e) e)
    if (inherits(got, "ricemath_mie_error")) {
      if (got$status != row$code || (row$field != "-" && got$field != row$field)) {
        bad <- c(bad, paste(row$function_name, row$location, "error", got$status, got$field))
      }
    } else if (row$code != 0L || to_hex(flat(row, got)) != row$expected) {
      bad <- c(bad, paste(row$function_name, row$location, "bits"))
    }
  }
  expect_equal(head(bad, 10), character())
  expect_true(all(c("q_ext", "coefficients", "amplitude_s1", "terms", "relative_index") %in% seen))
})
