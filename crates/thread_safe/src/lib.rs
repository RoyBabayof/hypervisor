use std::cell::UnsafeCell;

// Learn threads again from the mos book

pub struct Atomic<T> {
    data_type: UnsafeCell<T>,
}
impl<T> Atomic<T> {
    pub fn new(data_type: T) -> Self {
        Self {
            data_type: UnsafeCell::new(data_type),
        }
    }
}

/// Wrapper to shared resources that needs to be mutated T
pub struct ThreadSafe<T> {
    used: Atomic<bool>,
    // a unsafe cell tells the compiler this struct can mutate T even through its a shared value
    data: UnsafeCell<T>,
}

impl<T> ThreadSafe<T> {
    pub fn new(data: T) -> Self {
        let unsafe_shared_resoruce = UnsafeCell::new(data);
        Self {
            used: Atomic::new(false),
            data: unsafe_shared_resoruce,
        }
    }
    pub fn get(&self) {}
}
