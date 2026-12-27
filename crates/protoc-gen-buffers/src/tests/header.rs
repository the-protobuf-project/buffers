//! The header of the generated files is one value for the whole process, and the
//! tests run in threads of one process: a run that sets it up must not show another
//! run a half-made one.

use crate::run::setup;
use buffers_core::provenance::{Comment, Info, render};

#[test]
fn runs_at_the_same_time_all_show_the_same_credit() {
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..2000 {
                    setup();
                    let banner = render(Comment::Hash, &Info::default());
                    assert!(
                        banner.ends_with("\n# https://github.com/the-protobuf-project/buffers"),
                        "{banner}"
                    );
                }
            });
        }
    });
}
