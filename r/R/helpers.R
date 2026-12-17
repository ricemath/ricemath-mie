# Turn the list the C glue returns into a value or a condition.
.rm_finish <- function(res) {
  if (res$code != 0L) {
    kind <- bitwAnd(res$code, 255L)
    kinds <- c("invalid_input", "no_value", "null_pointer", "panic", "unknown_error")
    kind_name <- if (kind >= 1L && kind <= 5L) kinds[kind] else "unknown_error"
    msg <- paste0(kind_name, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c("ricemath_mie_error", "error", "condition"),
      list(message = msg, call = sys.call(-1), status = res$code, kind = kind_name,
           field = res$field, reason = res$reason)
    ))
  }
  res$value
}

#' Version of the C library
#'
#' @return A character string.
#' @export
version <- function() .Call(C_rmr_version)
