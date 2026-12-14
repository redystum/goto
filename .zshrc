# 1. Enable dynamic <Tab> completion for the `goto` command
source <(COMPLETE=zsh goto)

# 2. Wrapper function that intercepts `goto` and runs `cd` when a path is retur>
goto() {
  # If passing flags like --save or --help, run the binary directly
  if [[ "$1" == -* || -z "$1" ]]; then
    command goto "$@"
    return
  fi

  # Otherwise, capture stdout from the Rust binary and `cd` into it
  local target
  target="$(command goto "$@")"
  if [[ $? -eq 0 && -n "$target" ]]; then
    cd "$target"
  fi
}
