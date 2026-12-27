//! `give_back` on the thread the program started on, whose stack grows: no
//! harness, so that `main` is that thread. Not under Miri (README).

#[cfg(not(all(target_os = "linux", target_pointer_width = "64", not(miri))))]
fn main() {
    assert!(!stack_return::give_back(0, 0));
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", not(miri)))]
fn main() {
    linux::main();
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", not(miri)))]
mod linux {
    use std::hint::black_box;

    const MIB: usize = 1 << 20;

    fn resident() -> usize {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let line = status.lines().find(|l| l.starts_with("VmRSS")).unwrap();
        line.split_whitespace().nth(1).unwrap().parse().unwrap()
    }

    #[inline(never)]
    fn deep(levels: u64, at_the_end: &dyn Fn()) -> u64 {
        let here = black_box([levels; 8]);
        if levels == 0 {
            at_the_end();
            return 0;
        }
        let below = deep(levels - 1, at_the_end);
        assert_eq!(black_box(&here), &[levels; 8]);
        below + here[3]
    }

    pub fn main() {
        // Past the 8 MiB the stack may have when a program starts.
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: both calls take a local of the type they ask for.
        unsafe {
            assert_eq!(libc::getrlimit(libc::RLIMIT_STACK, &raw mut limit), 0);
            limit.rlim_cur = limit.rlim_max.min(100 << 20);
            assert_eq!(libc::setrlimit(libc::RLIMIT_STACK, &raw const limit), 0);
        }
        let before = resident();
        assert!(!stack_return::give_back(MIB, 64 * 1024), "nothing was deep");
        for levels in [30_000, 200_000, 100_000] {
            assert_eq!(deep(levels, &|| {}), levels * (levels + 1) / 2);
            assert!(
                resident() > before + levels as usize / 10,
                "the call was not deep"
            );
            assert!(stack_return::give_back(MIB, 64 * 1024));
            assert!(resident() < before + 3_000, "it stayed");
            assert!(!stack_return::give_back(MIB, 64 * 1024));
        }
        // Every live frame keeps its values.
        let sum = deep(50_000, &|| {
            deep(50_000, &|| {});
            assert!(stack_return::give_back(0, 0));
        });
        assert_eq!(sum, 50_000 * 50_001 / 2);
        println!("the first thread: ok");
    }
}
