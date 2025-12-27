use std::mem;

pub struct List {
    head: Link,
}
enum Link {
    Empty,
    More(Box<Node>),
}

struct Node {
    elem: i32,
    next: Link,
}

impl List {
    pub fn new() -> Self {
        // Creates a new list with head set to empty
        List { head: Link::Empty }
    }
    pub fn push(&mut self, elem: i32) {
        let new_node = Box::new(Node {
            elem: elem,
            // we have to swap here since we are only mutably borrowing self object.
            // mem::replace is an atomic swap
            next: mem::replace(&mut self.head, Link::Empty),
        });
        self.head = Link::More(new_node)
    }
    pub fn pop(&mut self) -> Option<i32> {
        match mem::replace(&mut self.head, Link::Empty) {
            Link::Empty => return None,
            Link::More(node) => {
                // move over the value
                self.head = node.next;
                Some(node.elem)
            }
        }
    }
}

impl Drop for List {
    fn drop(&mut self) {
        // Manually iterate through the list to avoid unbounded recursion.
        // We only manipulate Links (pointers/Box<Node>) here, not the element values.
        // This is more efficient than using pop(), which would unnecessarily move
        // element values out just to drop them. Here we only deal with pointer swaps.
        let mut cur_link = mem::replace(&mut self.head, Link::Empty);

        // While the current link contains a node...
        while let Link::More(mut boxed_node) = cur_link {
            // Take ownership of the next link (pointer swap only)
            cur_link = mem::replace(&mut boxed_node.next, Link::Empty);
            // boxed_node goes out of scope and gets dropped here.
            // Since its next field is now Empty, no recursive drop occurs.
        }
    }
}
