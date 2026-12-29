#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Ok(set) = bootloom_core::profile::Set::parse(data) {
        for profile in &set.profiles {
            if let Ok(resolved) = set.resolve(&profile.name) {
                let _ = bootloom_core::profile::answer(&resolved);
            }
        }
    }
});
