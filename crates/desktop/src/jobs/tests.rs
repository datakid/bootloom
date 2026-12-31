use super::*;

#[test]
fn queue_is_bounded_and_fifo() {
    let mut jobs = Jobs::default();
    for i in 0..65 {
        jobs.enqueue(Job {
            path: format!("{i}.iso").into(),
            expected: None,
            folder: None,
        });
    }
    assert_eq!(jobs.pending.len(), 64);
    assert_eq!(jobs.pending.pop_front().unwrap().name(), "0.iso");
    assert_eq!(jobs.pending.pop_back().unwrap().name(), "63.iso");
    assert_eq!(jobs.events.len(), 1);
}

#[test]
fn cancellation_releases_active_slot_without_a_report() {
    let (tx, rx) = mpsc::channel();
    let state = Arc::new(State::default());
    let mut jobs = Jobs {
        active: Some(Active {
            started: std::time::Instant::now(),
            copying: false,
            path: "x.iso".into(),
            name: "image.iso".into(),
            state: state.clone(),
            result: rx,
        }),
        ..Default::default()
    };
    jobs.cancel();
    assert!(state.cancel.load(Ordering::Relaxed));
    tx.send(Err(Error::Cancelled)).unwrap();
    jobs.poll(&egui::Context::default());
    assert!(jobs.history.is_empty());
    assert!(jobs.progress().is_none());
    assert!(jobs.events[0].contains("cancelled"));
}

#[test]
fn disconnected_inventory_is_not_success() {
    let (tx, rx) = mpsc::channel();
    let mut jobs = Jobs {
        scan: Some(rx),
        ..Default::default()
    };
    drop(tx);
    jobs.poll(&egui::Context::default());
    assert!(!jobs.scanning());
    assert!(jobs.inventory_error.is_some());
}
