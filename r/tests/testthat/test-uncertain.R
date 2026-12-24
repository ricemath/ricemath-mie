# A small offline test class: first-order uncertain numbers with tracked sources, so that
# reuse of one input in two calls keeps its correlation.
u <- function(v, d = numeric()) structure(list(v = v, d = d), class = "uncertain")
src <- function(v, s, id) u(v, setNames(s, id))
nominal.uncertain <- function(x) x$v
std_dev.uncertain <- function(x) sqrt(sum(x$d^2))
covariance.uncertain <- function(a, b) {
  ids <- intersect(names(a$d), names(b$d))
  sum(a$d[ids] * b$d[ids])
}
lin <- function(a, b, f) {
  a <- if (inherits(a, "uncertain")) a else u(a)
  b <- if (inherits(b, "uncertain")) b else u(b)
  ids <- union(names(a$d), names(b$d))
  da <- setNames(rep(0, length(ids)), ids)
  db <- da
  da[names(a$d)] <- a$d
  db[names(b$d)] <- b$d
  f(a, b, da, db)
}
Ops.uncertain <- function(e1, e2) {
  lin(e1, e2, function(a, b, da, db) switch(.Generic,
    "+" = u(a$v + b$v, da + db),
    "-" = u(a$v - b$v, da - db),
    "*" = u(a$v * b$v, a$v * db + b$v * da),
    stop("unsupported")))
}
registerS3method("Ops", "uncertain", Ops.uncertain, envir = asNamespace("base"))
registerS3method("nominal", "uncertain", nominal.uncertain, envir = asNamespace("ricemath"))
registerS3method("std_dev", "uncertain", std_dev.uncertain, envir = asNamespace("ricemath"))
registerS3method("covariance", "uncertain", covariance.uncertain, envir = asNamespace("ricemath"))

m <- complex(real = 1.5, imaginary = 0.25)

test_that("plain calls are unchanged", {
  expect_false(is.object(size_parameter(1, 0.5, 1)))
  expect_equal(size_parameter(1, 0.5, 1), 2 * pi * 1 / 0.5)
})

test_that("an uncertain radius gives the first-order standard deviation", {
  r <- src(1, 0.01, "r")
  x <- size_parameter(r, 0.5, 1)
  expect_s3_class(x, "uncertain")
  expect_equal(nominal(x), size_parameter(1, 0.5, 1))
  expect_equal(std_dev(x), 2 * pi / 0.5 * 0.01, tolerance = 1e-9)
})

test_that("all-exact uncertain inputs give zero deviation", {
  x <- size_parameter(u(1), 0.5, 1)
  expect_equal(std_dev(x), 0)
})

test_that("one input reused in two calls is correlated", {
  r <- src(1, 0.01, "r")
  expect_equal(std_dev(size_parameter(r, 0.5, 1) - size_parameter(r, 0.5, 1)), 0)
  d <- size_parameter(r, 0.5, 1) - size_parameter(r, 0.25, 1)
  expect_equal(std_dev(d), abs(2 * pi * (1 / 0.5 - 1 / 0.25)) * 0.01, tolerance = 1e-9)
})

test_that("a complex index and a complex result work", {
  x <- src(1.5, 0.01, "x")
  q <- rayleigh_q_sca(0.01, src(1.5, 0.01, "mr"))
  expect_equal(nominal(q), rayleigh_q_sca(0.01, 1.5 + 0i))
  ri <- relative_index(m, src(1, 0.01, "n"))
  expect_s3_class(ri, "ricemath_uncertain_complex")
  expect_equal(nominal(ri$real), Re(relative_index(m, 1)))
})

test_that("correlated inputs reach C with a correlation matrix", {
  a <- src(0.01, 0.001, "s")
  b <- src(0.02, 0.002, "s")
  expect_equal(nominal(size_parameter(a, b, 1)), size_parameter(0.01, 0.02, 1))
  # both relative deviations are 10 percent and fully correlated, so the ratio is exact
  expect_lt(std_dev(size_parameter(a, b, 1)), 1e-9)
  expect_gt(std_dev(size_parameter(a, src(0.02, 0.002, "other"), 1)), 0.1)
})

test_that("bad deviations raise an error naming std_dev", {
  bad <- u(1, c(s = -1))
  bad$d <- c(s = NaN)
  e <- tryCatch(size_parameter(bad, 0.5, 1), error = function(e) e)
  expect_s3_class(e, "ricemath_mie_error")
  expect_match(conditionMessage(e), "std_dev")
  expect_error(size_parameter(src(-1, 0.1, "r"), 0.5, 1), class = "ricemath_mie_error")
})

test_that("batch functions reject uncertain elements", {
  expect_error(mean_q_ext(list(src(1, 0.1, "a")), c(1), m), class = "ricemath_type_error")
  expect_error(mean_q_ext(src(1, 0.1, "a"), c(1), m), class = "ricemath_type_error")
})
