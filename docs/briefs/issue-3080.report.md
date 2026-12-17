Result: done
Pushed: local 82f311f0 (one commit with #2996 and #4003)
Gate: green
Tests: a_method_on_an_async_tasks_undecided_number_is_refused (.nika + .stderr, NK1210) passes --both-settings; on the unfixed binary the issue's probe passed the checker (`nikaia check` printed "Checked") and `a.abs()` on such a task failed in rustc (NK1343 ambiguous numeric type); filters async 236, task 166, number 87 ok; clippy, fmt, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A task of `async fn` whose body ends in a number nothing typed is that number (Part I 8.2, ADR-285): a method an integer lacks, `a.join()`, is refused with NK1210, and one it has, `a.abs()`, runs, where both reached rustc
Issue: wrong I7: the method check was right; the task's binding held no open number (check_numbers4.nika number_shaped/literals_in/open_numbers_in did not read `async fn { ... }`), so `open_number_typed` found none and check_core_call_on fell to the unnamed-type path that refuses nothing
Friction: none
