//! Plenty Plants' app logic without screens (part 1 begins it): what's kept in Plenty Core's store, the takeover of
//! 0.20.4, the changes people make to what's kept (with the bin), and the `Phone` trait with a fake for tests. Part 2
//! adds Plenty Connect's round with photos, Home Assistant's sensors, the weather, other-device and folder sync, Your
//! data, Backups, the daily reminder and its buttons, Diagnose, the widget and shortcuts, and the PDFs.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod fake;
pub mod keep;
pub mod phone;
pub mod takeover;
