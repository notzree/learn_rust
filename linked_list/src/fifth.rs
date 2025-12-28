use std::mem;

pub struct List<'a, T> {
    // store pointers for head and tail
    head: Link<T>,
    tail: Option<&'a mut Node<T>>,
}

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

impl<'a, T> List<'a, T> {
    // for our implementation, we push onto the tail, pop from head
    pub fn new() -> Self {
        List {
            head: None,
            tail: None,
        }
    }

    pub fn push(&'a mut self, elem: T) {
        let new_tail = Box::new(Node {
            elem: elem,
            // When you push onto the tail, your next is always None
            next: None,
        });

        let new_tail = match self.tail.take() {
            Some(old_tail) => {
                // if old tail existed, update it to point to the new tail
                old_tail.next = Some(new_tail);
                old_tail.next.as_deref_mut()
            }
            None => {
                // if old tail didn't exist
                self.head = Some(new_tail);
                self.head.as_deref_mut()
            }
        };
        self.tail = new_tail;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            // need to move the node out of the box so we can access T.
            // we need ownership of the Node (since we want to drop it.)
            let head = *old_head; // drop box, then at end of function we also drop node.
            self.head = head.next;
            if self.head.is_none() {
                self.tail = None;
            }
            head.elem
        })
    }
}
