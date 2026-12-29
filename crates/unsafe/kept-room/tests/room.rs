//! What a room gives back and frees. Miri reports a room that is lost or freed
//! twice, or with another layout than it was allocated with.

use kept_room::{Room, mark_thread, thread_is_marked};
use std::cell::RefCell;
use std::rc::Rc;

fn room_of<T>(capacity: usize) -> (Room, *const u8) {
    let list = Vec::<T>::with_capacity(capacity);
    let at = list.as_ptr().cast::<u8>();
    let mut room = Room::new();
    room.put(list);
    (room, at)
}

#[test]
fn a_fitting_type_gets_the_room() {
    let (mut room, at) = room_of::<u64>(16);
    assert_eq!(room.bytes(), 128);
    let mut list: Vec<i64> = room.take();
    assert_eq!(list.as_ptr().cast::<u8>(), at);
    assert_eq!((list.len(), list.capacity()), (0, 16));
    assert_eq!(room.bytes(), 0);
    list.extend(0..40);
    assert_eq!(list.iter().sum::<i64>(), 780);
    assert_eq!(room.take::<i64>().capacity(), 0);
}

#[test]
fn a_view_of_one_text_makes_room_for_a_view_of_the_next() {
    let mut room = Room::new();
    let mut at = None;
    for n in 0..4 {
        let text = format!("a{n} b{n} c{n}");
        let mut words: Vec<&str> = room.take();
        words.extend(text.split(' '));
        assert_eq!(words.len(), 3);
        assert_eq!(
            *at.get_or_insert(words.as_ptr() as usize),
            words.as_ptr() as usize
        );
        room.put(words);
    }
}

#[test]
fn a_smaller_type_gets_a_new_list_and_the_room_stays() {
    let (mut room, _) = room_of::<u64>(16);
    let mut list: Vec<u32> = room.take();
    assert_eq!(list.capacity(), 0);
    list.push(1);
    assert_eq!(room.bytes(), 128);
}

#[test]
fn a_differently_aligned_type_gets_a_new_list_and_the_room_stays() {
    let (mut room, _) = room_of::<[u8; 8]>(16);
    let mut list: Vec<u64> = room.take();
    assert_eq!(list.capacity(), 0);
    list.push(1);
    assert_eq!(room.bytes(), 128);
    assert_eq!(room.take::<[u8; 8]>().capacity(), 16);
}

#[test]
fn items_of_size_0_have_no_room() {
    let (mut room, _) = room_of::<u64>(4);
    room.put(vec![(), (), ()]);
    assert_eq!(room.bytes(), 32);
    let mut list: Vec<()> = room.take();
    list.push(());
    assert_eq!(list.len(), 1);
    assert_eq!(room.bytes(), 32);
    let mut none = Room::new();
    none.put(vec![()]);
    assert_eq!(none.bytes(), 0);
    assert_eq!(none.take::<()>().len(), 0);
}

#[test]
fn put_drops_the_items_and_frees_the_room_before() {
    let item = Rc::new(());
    let mut room = Room::new();
    room.put(vec![item.clone(), item.clone()]);
    assert_eq!(Rc::strong_count(&item), 1);
    room.put(Vec::<u8>::with_capacity(100));
    assert_eq!(room.bytes(), 100);
    // A list without memory leaves what is held.
    room.put(Vec::<u64>::new());
    assert_eq!(room.bytes(), 100);
}

#[test]
fn a_room_is_dropped_with_and_without_memory() {
    drop(Room::new());
    drop(Room::default());
    let (room, _) = room_of::<u64>(16);
    drop(room);
    let (mut room, _) = room_of::<u64>(16);
    drop(room.take::<u64>());
    drop(room);
}

#[test]
fn a_room_is_freed_on_another_thread() {
    let (mut room, _) = room_of::<u64>(16);
    std::thread::spawn(move || assert_eq!(room.take::<u64>().capacity(), 16))
        .join()
        .unwrap();
}

#[test]
fn a_thread_holds_a_room_and_frees_it_at_its_end() {
    std::thread::spawn(|| {
        let (mut room, at) = room_of::<u64>(16);
        room.swap_with_thread();
        assert_eq!(room.bytes(), 0);
        let (mut other, _) = room_of::<u64>(2);
        other.swap_with_thread();
        assert_eq!(other.bytes(), 128);
        let list: Vec<u64> = other.take();
        assert_eq!(list.as_ptr().cast::<u8>(), at);
        // The room of 2 items stays with the thread.
    })
    .join()
    .unwrap();
    let mut room = Room::new();
    room.swap_with_thread();
    assert_eq!(room.bytes(), 0);
}

thread_local! {
    static LATE: RefCell<Option<Late>> = const { RefCell::new(None) };
}

/// Offers its room while the thread ends.
struct Late(Room);

impl Drop for Late {
    fn drop(&mut self) {
        self.0.swap_with_thread();
        self.0.swap_with_thread();
        assert_eq!(self.0.bytes(), 128);
    }
}

#[test]
fn a_room_offered_while_the_thread_ends_is_freed() {
    // Both orders of the two destructors: the thread's room first, and last.
    for held_first in [false, true] {
        std::thread::spawn(move || {
            let late = Late(room_of::<u64>(16).0);
            if held_first {
                Room::new().swap_with_thread();
            }
            LATE.with(|slot| *slot.borrow_mut() = Some(late));
            Room::new().swap_with_thread();
        })
        .join()
        .unwrap();
    }
}

#[test]
fn a_mark_is_the_threads_own() {
    std::thread::spawn(|| {
        assert!(!thread_is_marked());
        mark_thread();
        assert!(thread_is_marked());
        std::thread::spawn(|| assert!(!thread_is_marked()))
            .join()
            .unwrap();
    })
    .join()
    .unwrap();
}
