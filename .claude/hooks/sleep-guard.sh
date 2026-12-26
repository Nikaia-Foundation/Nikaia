#!/bin/bash
# PreToolUse hook (Bash): refuses waiting with `sleep` (owner, 2026-12-26). A
# fixed pause goes on after the build it waits for has ended. Shell, not
# Nikaia, like push-guard.sh: a guard must not need the compiler.
#
# Refused: more than 10 seconds of `sleep` in one command, all of its sleeps
# added up, and in a foreground loop a `sleep` of more than 1 second.
# Allowed: a background loop (run_in_background) that asks at most every 10
# seconds, and pauses of up to 60 seconds between tries of a `git push` or
# `git fetch` in a loop. A length that is no number (`sleep $N`) counts as too
# long. A sleep inside a script file is not seen. Exit 2 with the reason on
# stderr refuses; exit 0 lets the command run.

input=$(cat)
case "$input" in *sleep*) ;; *) exit 0 ;; esac
cmd=$(printf '%s' "$input" | jq -r '.tool_input.command // ""')
back=$(printf '%s' "$input" | jq -r '.tool_input.run_in_background // false')

# Every `sleep` that stands where a command starts, with its lengths.
found=$(printf '%s\n' "$cmd" | grep -oP '(?:^|[;&|({`]|\b(?:do|then|else|time|exec|command)\s|\btimeout\s+\S+\s|-c\s+["'\''])\s*sleep\s+\K[^;&|)}`"'\''#<>]+')
[ -n "$found" ] || exit 0

read -r total longest < <(printf '%s\n' "$found" | awk '
  BEGIN { unit["s"] = 1; unit["m"] = 60; unit["h"] = 3600; unit["d"] = 86400 }
  {
    one = 0
    for (i = 1; i <= NF; i++) {
      if ($i !~ /^[0-9]*\.?[0-9]+[smhd]?$/) { one += 1000000; continue }
      u = substr($i, length($i)); one += ($i + 0) * (u in unit ? unit[u] : 1)
    }
    all += one; if (one > most) most = one
  }
  END { printf "%d %d\n", all + 0.999, most + 0.999 }')

loop=
printf '%s\n' "$cmd" | grep -qP '(^|[;&|({]|\s)(for|while|until)\s[\s\S]*' &&
  printf '%s\n' "$cmd" | grep -qP '(^|[;\s])do(\s|$)' && loop=1

if [ -n "$loop" ]; then
  if printf '%s\n' "$cmd" | grep -qP '\bgit\s+(-C\s+\S+\s+)?(push|fetch)\b'; then most=60
  elif [ "$back" = true ]; then most=10
  else most=1; fi
  [ "$longest" -le "$most" ] && exit 0
else
  [ "$total" -le 10 ] && exit 0
fi

echo "sleep-guard: refused, no waiting with \`sleep\` (over 10 seconds, or in a loop)." >&2
echo "Start the build or test itself with \`run_in_background\`: its end wakes you, no pause needed. Or run it in the foreground with a long \`timeout\`. For a process already running: \`timeout 590 tail --pid=PID -f /dev/null\`, which returns when it ends." >&2
exit 2
