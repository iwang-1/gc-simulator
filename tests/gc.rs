use gc_simulator::garbage_coll::{mark_and_sweep, reference_counting, stop_and_copy};
use gc_simulator::Memory;

fn lines(s: &[&str]) -> Vec<String> {
    s.iter().map(|l| l.to_string()).collect()
}

fn mem() -> Memory {
    // stack roots 0 and 2; 0 -> 1; 3 is garbage pointing at 1
    Memory {
        stack: vec![vec![0, 2]],
        heap: vec![
            Some(("a".into(), vec![1])),
            Some(("b".into(), vec![])),
            Some(("c".into(), vec![])),
            Some(("d".into(), vec![1])),
            None,
            None,
            None,
            None,
        ],
    }
}

#[test]
fn refcount_frees_when_last_reference_pops() {
    let m = reference_counting(lines(&["Ref Stack 1", "Ref Heap 1 2", "Pop"]));
    assert!(m.stack.is_empty());
    assert_eq!(m.heap[1], (None, 0));
    assert_eq!(m.heap[2], (None, 0)); // freed transitively
}

#[test]
fn refcount_counts_shared_references() {
    let m = reference_counting(lines(&["Ref Stack 1 2", "Ref Heap 1 3", "Ref Heap 2 3"]));
    assert_eq!(m.heap[3].1, 2);
}

#[test]
fn mark_and_sweep_clears_unreachable() {
    let mut m = mem();
    mark_and_sweep(&mut m);
    assert!(m.heap[0].is_some() && m.heap[1].is_some() && m.heap[2].is_some());
    assert!(m.heap[3].is_none());
}

#[test]
fn stop_and_copy_compacts_reachable_objects_into_to_space() {
    let mut m = mem();
    stop_and_copy(&mut m, 0);
    let live: Vec<_> = (4..8).filter(|&i| m.heap[i].is_some()).collect();
    assert_eq!(live.len(), 3);
    // stack roots were rewritten to the new locations
    assert!(m.stack[0].iter().all(|&r| r >= 4));
}
