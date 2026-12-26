#!/bin/bash
# PreToolUse hook (Bash): refuses a session's hand push to develop (owner,
# 2026-12-19). Only the integrating driver pushes develop (#3826); it pushes
# from its own process, which no hook sees. Shell, not Nikaia, by the owner's
# exception: a guard must not need the compiler.
#
# Refused: a refspec whose destination is develop or refs/heads/develop
# (HEAD:develop, +HEAD:refs/heads/develop, develop), --all, --mirror, and a
# push without refspec (or with HEAD) from the branch develop. Words are split
# roughly like a shell: quotes group, ; & | ( ) and newlines end a command;
# `cd DIR` and `git -C DIR` name the checkout. Exit 2 with the reason on
# stderr refuses; exit 0 lets the command run.

input=$(cat)
cmd=$(printf '%s' "$input" | jq -r '.tool_input.command // ""')
case "$cmd" in *push*) ;; *) exit 0 ;; esac
cwd=$(printf '%s' "$input" | jq -r '.cwd // "."')
cd "$cwd" 2>/dev/null || cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0

refuse() {
  echo "push-guard: refused, $1." >&2
  echo "Only the integrating driver pushes develop (#3826, docs/supervisor.md). Push your lane's queue ref \`queue/<lane>\` instead; the integrator lands it." >&2
  exit 2
}

writes_develop() { # $1 refspec, $2 branch of the checkout
  local dest=${1#+}
  dest=${dest##*:}
  if [ "$dest" = HEAD ]; then [ "$2" = develop ]; return; fi
  [ "$dest" = develop ] || [ "$dest" = refs/heads/develop ]
}

check() { # one command's words in "${words[@]}"; dir in $dir
  local n=${#words[@]} i=1 here=$dir
  if [ "$n" -ge 2 ] && [ "${words[0]}" = cd ]; then dir=${words[1]}; return; fi
  [ "$n" -ge 2 ] && [ "${words[0]}" = git ] || return
  while [ $i -lt $n ]; do
    case "${words[i]}" in
      -C) here=${words[i+1]}; i=$((i + 2)) ;;
      -c|--git-dir|--work-tree|--namespace) i=$((i + 2)) ;;
      -*) i=$((i + 1)) ;;
      *) break ;;
    esac
  done
  [ "${words[i]}" = push ] || return
  local pos=() w
  for w in "${words[@]:i+1}"; do
    case "$w" in
      --all|--mirror) refuse "\`$w\` writes every branch, develop too" ;;
      -*) ;;
      *) pos+=("$w") ;;
    esac
  done
  local branch
  branch=$(cd "$here" 2>/dev/null && git rev-parse --abbrev-ref HEAD 2>/dev/null)
  if [ ${#pos[@]} -lt 2 ]; then
    [ "$branch" = develop ] && refuse "a push without a refspec from the branch develop writes develop"
    return
  fi
  for w in "${pos[@]:1}"; do
    writes_develop "$w" "$branch" && refuse "\`$w\` writes develop"
  done
}

# Split into commands and words.
dir=.
words=()
word= open= quote=
for ((k = 0; k < ${#cmd}; k++)); do
  c=${cmd:k:1}
  if [ -n "$quote" ]; then
    if [ "$c" = "$quote" ]; then quote=; else word+=$c; fi
    continue
  fi
  case "$c" in
    "'"|'"') quote=$c; open=1 ;;
    ' '|$'\t') [ -n "$open" ] && words+=("$word"); word= open= ;;
    ';'|'&'|'|'|'('|')'|$'\n')
      [ -n "$open" ] && words+=("$word"); word= open=
      [ ${#words[@]} -gt 0 ] && check; words=() ;;
    *) word+=$c; open=1 ;;
  esac
done
[ -n "$open" ] && words+=("$word")
[ ${#words[@]} -gt 0 ] && check
exit 0
