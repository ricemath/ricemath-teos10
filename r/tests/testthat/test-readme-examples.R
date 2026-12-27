# Given the R page r/README.md, when its examples run in order in one new environment, then none stops.
# Given a package without its page, when the test runs, then the test fails.
# The examples that only show a call (no library() line) are left out, and so are the installation commands.

readme_r_examples <- function(path) {
  lines <- readLines(path, warn = FALSE)
  starts <- which(lines == "```r")
  examples <- character(0)
  for (s in starts) {
    end <- which(seq_along(lines) > s & lines == "```")[1]
    block <- lines[(s + 1):(end - 1)]
    if (any(grepl("^library\\(ricemathteos10\\)", block))) {
      examples <- c(examples, paste(block, collapse = "\n"))
    }
  }
  examples
}

test_that("the R page is present and has examples", {
  readme <- test_path("..", "..", "README.md")
  expect_true(file.exists(readme))
  expect_gte(length(readme_r_examples(readme)), 3)
})

test_that("every example of the R page runs in order in one new environment", {
  readme <- test_path("..", "..", "README.md")
  expect_true(file.exists(readme), info = "the R page r/README.md is missing")
  examples <- readme_r_examples(readme)
  env <- new.env(parent = globalenv())
  for (code in examples) {
    eval(parse(text = code, keep.source = FALSE), envir = env)
  }
  expect_true(length(examples) >= 3)
})
