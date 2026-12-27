# Runs the R examples of r/README.md in order, in one new environment.
# Installation commands and blocks that only show a call (no library() line) are left out.
# An example that stops fails this test. A missing page fails this test too.

test_that("Given the R page, when its examples run in order, then each one runs without error", {
  page <- testthat::test_path("..", "..", "README.md")
  expect_true(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  starts <- grep("^```r\\s*$", lines)
  ends <- vapply(starts, function(s) {
    e <- which(grepl("^```\\s*$", lines))
    min(e[e > s])
  }, integer(1))
  blocks <- lapply(seq_along(starts), function(i) {
    lines[(starts[i] + 1):(ends[i] - 1)]
  })
  examples <- Filter(function(b) any(grepl("library(ricemathquad)", b, fixed = TRUE)), blocks)
  expect_gt(length(examples), 0)
  env <- new.env()
  for (i in seq_along(examples)) {
    code <- paste(examples[[i]], collapse = "\n")
    expect_error(eval(parse(text = code), envir = env), NA,
      label = paste("example", i))
  }
})
