# The example of r/README.md prints the text block after it.

block <- function(lines, language) {
  start <- which(lines == paste0("```", language))[1L]
  end <- which(lines == "```")
  end <- end[end > start][1L]
  list(text = lines[seq(start + 1L, end - 1L)], end = end)
}

test_that("the example of the README prints what the README says", {
  path <- "../../README.md"
  skip_if_not(file.exists(path), "the README is not next to the tests")
  lines <- readLines(path)
  lines <- lines[seq(grep("^## One complete example", lines), length(lines))]
  code <- block(lines, "r")
  expected <- block(lines[seq(code$end + 1L, length(lines))], "text")$text
  printed <- capture.output(eval(parse(text = code$text), envir = new.env()))
  expect_equal(printed, expected)
})
