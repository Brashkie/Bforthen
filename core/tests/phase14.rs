// SPDX-License-Identifier: GPL-3.0-or-later
//! Progress bar of the autonomous sessions.

use bforthen::progress::{hms, render};

#[test]
fn bar_format() {
    assert_eq!(hms(0), "0:00:00");
    assert_eq!(hms(3 * 3600 + 5 * 60 + 9), "3:05:09");

    // it starts empty
    let s = render(0, 3 * 3600, 0, 24 * 3600, None);
    assert!(
        s.contains("  0% · 3:00:00 of 3 h left · total 0.0/24 h"),
        "{s}"
    );
    assert_eq!(s.matches('█').count(), 0);

    // halfway through the session, with hours already accumulated and a task running
    let s = render(5400, 3 * 3600, 6648, 24 * 3600, Some(("evolutionary", 250)));
    assert!(s.contains(" 50% · 1:30:00 of 3 h left"), "{s}");
    assert!(s.contains("total 3.3/24 h"), "{s}");
    assert!(s.ends_with("· evolutionary 4:10"), "{s}");
    assert_eq!(s.matches('█').count(), 6);

    // past the time: 100 % without overflowing, waiting for the last task
    let s = render(
        3 * 3600 + 120,
        3 * 3600,
        0,
        24 * 3600,
        Some(("matrices", 599)),
    );
    assert!(s.contains("100% · finishing the last task"), "{s}");
    assert_eq!(s.matches('█').count(), 12);

    // it fits in an 80-column terminal (a line that wraps cannot be redrawn)
    let s = render(5400, 3 * 3600, 80000, 24 * 3600, Some(("integrity", 599)));
    assert!(s.chars().count() <= 80, "{} > 80: {s}", s.chars().count());
}
