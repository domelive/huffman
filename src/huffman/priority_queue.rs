//! A simple implementation of a Priority Queue in Rust.
//! This module provides a `PriorityQueue` struct with methods to create a new queue,
//! push items onto it, and pop the highest priority item.
//! The priority is determined by the natural ordering of the items (i.e., the `Ord` trait).

// ====================================================
// Struct Definition
// ====================================================
pub struct PriorityQueue<T: Ord> {
    data: Vec<T>
}

// ====================================================
// Core Logic
// ====================================================
impl<T: Ord> PriorityQueue<T> {
    /// Creates a new, empty `PriorityQueue`.
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// Creates a `PriorityQueue` from a vector of `T`.
    pub fn heapify(data: Vec<T>) -> Self {
        let mut pq = Self { data };
        let start_idx = (pq.len() / 2).saturating_sub(1);
        for i in (0..=start_idx).rev() {
            pq.sift_down(i);
        }
        pq
    }

    /// Pushes an item onto the 
    /// 
    /// # Arguments
    /// * `item` - The item to be pushed onto the queue.
    pub fn push(&mut self, item: T) {
        self.data.push(item);
        let last_idx = self.len() - 1;
        self.bubble_up(last_idx);
    }

    /// Pops the highest priority item from the `PriorityQueue`.
    /// 
    pub fn pop(&mut self) -> Option<T> {
        let last = self.extract_min();
        self.sift_down(0);
        last
    }

    /// Peeks at the highest priority item without removing it from the `PriorityQueue`.
    /// 
    /// # Returns
    /// * `Option<&T>` - A reference to the highest priority item if the queue is not empty, otherwise `None`.
    ///
    pub fn peek_min(&self) -> Option<&T> {
        self.data.first()
    }

    /// Checks if the `PriorityQueue` is empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns the number of items in the `PriorityQueue`.
    pub fn len(&self) -> usize {
        self.data.len()
    }
}


// ====================================================
// Core Logic
// ====================================================
impl<T: Ord> PriorityQueue<T> {
    /// Helper function to get the parent index of a given index.
    /// 
    /// # Arguments
    /// * `index` - The index of the element whose parent index is to be found.
    ///
    /// # Returns
    /// * `Option<usize>` - The parent index if it exists, otherwise `None`.
    fn parent_index(&self, index: usize) -> Option<usize> {
        if index == 0 {
            None
        } else {
            Some((index - 1) / 2)
        }
    }

    /// Helper function to get the left child index of a given index.
    /// 
    /// # Arguments
    /// * `index` - The index of the element whose left child index is to be found.
    ///
    /// # Returns
    /// * `usize` - The left child index.
    fn left_child_index(&self, index: usize) -> usize {
        2 * index + 1
    }

    /// Helper function to check if a given index has a left child.
    /// 
    /// # Arguments
    /// * `index` - The index of the element to check.
    ///
    /// # Returns
    /// * `bool` - `true` if the element has a left child
    fn has_left_child(&self, index: usize) -> bool {
        self.left_child_index(index) < self.len()
    }

    /// Helper function to check if a given index has a right child.
    /// 
    /// # Arguments
    /// * `index` - The index of the element to check.
    ///
    /// # Returns
    /// * `bool` - `true` if the element has a right child
    fn has_right_child(&self, index: usize) -> bool {
        self.right_child_index(index) < self.len()
    }

    /// Helper function to get the right child index of a given index.
    /// 
    /// # Arguments
    /// * `index` - The index of the element whose right child index is to be found.
    ///
    /// # Returns
    /// * `usize` - The right child index.
    fn right_child_index(&self, index: usize) -> usize {
        2 * index + 2
    }

    /// Extracts the highest priority item from the `PriorityQueue`.
    /// 
    /// # Returns
    /// * `Option<T>` - The highest priority item if the queue is not empty, otherwise `None`.
    fn extract_min(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        Some(self.data.swap_remove(0))
    }
    
    /// Helper function to maintain the heap property by bubbling up an element.
    /// 
    /// # Arguments
    /// * `index` - The index of the element to bubble up.
    fn bubble_up(&mut self, index: usize) {
        let mut i = index;
        while i > 0 {
            let parent_idx = match self.parent_index(i) {
                Some(idx) => idx,
                None => break,
            };

            if self.data[i] < self.data[parent_idx] {
                self.data.swap(i, parent_idx);
                i = parent_idx;
            } else {
                break;
            }
        }
    }

    /// Helper function to maintain the heap property by sifting down an element.
    /// 
    /// # Arguments
    /// * `index` - The index of the element to sift down.
    fn sift_down(&mut self, index: usize) {
        let mut i = index;

        loop {
            let left_idx  = self.left_child_index(i);
            let right_idx = self.right_child_index(i);
            let mut smallest_idx = i;

            if self.has_left_child(i) && self.data[left_idx] < self.data[smallest_idx] {
                smallest_idx = left_idx;
            }
            
            if self.has_right_child(i) && self.data[right_idx] < self.data[smallest_idx] {
                smallest_idx = right_idx;
            }

            if smallest_idx != i {
                self.data.swap(i, smallest_idx);
                i = smallest_idx;
            } else {
                break;
            }
        }
    }
}

// ====================================================
// Trait Implementations
// ====================================================
impl<T: Ord> Default for PriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ====================================================
// Module Tests
// ====================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_is_empty() {
        let pq: PriorityQueue<i32> = PriorityQueue::new();
        assert!(pq.is_empty());
        assert_eq!(pq.len(), 0);
        assert_eq!(pq.peek_min(), None);
    }

    #[test]
    fn test_push_and_pop_basic() {
        let mut pq = PriorityQueue::new();
        
        pq.push(10);
        pq.push(5);
        pq.push(20);
        pq.push(1);

        assert_eq!(pq.len(), 4);
        assert_eq!(pq.peek_min(), Some(&1));

        assert_eq!(pq.pop(), Some(1));
        assert_eq!(pq.pop(), Some(5));
        assert_eq!(pq.pop(), Some(10));
        assert_eq!(pq.pop(), Some(20));
        
        assert_eq!(pq.pop(), None);
    }

    #[test]
    fn test_duplicates() {
        let mut pq = PriorityQueue::new();
        pq.push(5);
        pq.push(2);
        pq.push(5);
        pq.push(2);

        assert_eq!(pq.pop(), Some(2));
        assert_eq!(pq.pop(), Some(2));
        assert_eq!(pq.pop(), Some(5));
        assert_eq!(pq.pop(), Some(5));
        assert_eq!(pq.pop(), None);
    }

    #[test]
    fn test_heapify() {
        let data = vec![10, 40, 5, 15, 30];
        let mut pq = PriorityQueue::heapify(data);

        assert_eq!(pq.len(), 5);
        assert_eq!(pq.pop(), Some(5));
        assert_eq!(pq.pop(), Some(10));
        assert_eq!(pq.pop(), Some(15));
        assert_eq!(pq.pop(), Some(30));
        assert_eq!(pq.pop(), Some(40));
    }

    #[test]
    fn test_string_ordering() {
        let mut pq = PriorityQueue::new();
        pq.push("Orange");
        pq.push("Apple");
        pq.push("Banana");

        assert_eq!(pq.pop(), Some("Apple"));
        assert_eq!(pq.pop(), Some("Banana"));
        assert_eq!(pq.pop(), Some("Orange"));
    }

    #[test]
    fn test_stress_reverse_order() {
        let mut pq = PriorityQueue::new();
        for i in (0..100).rev() {
            pq.push(i);
        }

        assert_eq!(pq.len(), 100);

        for i in 0..100 {
            assert_eq!(pq.pop(), Some(i));
        }
    }
}
