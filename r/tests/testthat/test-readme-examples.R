# Runs the R examples of r/README.md in order, in one new environment.
# Skipped: the install commands (sh blocks, not r blocks) and the r blocks that
# only show a call (no print()). A missing page fails the test.
page <- test_path("..", "..", "README.md")

test_that("every R example of the page runs in order without error", {
  expect_true(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  starts <- which(lines == "```r")
  blocks <- lapply(starts, function(s) {
    end <- s + which(lines[(s + 1):length(lines)] == "```")[1]
    lines[(s + 1):(end - 1)]
  })
  shows <- Filter(function(b) any(grepl("print(", b, fixed = TRUE)), blocks)
  expect_gt(length(shows), 0)
  env <- new.env(parent = globalenv())
  for (b in shows) {
    capture.output(eval(parse(text = b), envir = env))
  }
  expect_true(TRUE)
})
