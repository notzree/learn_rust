use std::cell::Ref;
use std::cell::RefCell;
use std::cell::RefMut;
use std::rc::Rc;

pub struct IntoIter<T>(List<T>);
// Option of a refcell borrowed node (pointer) with lifetime 'a containing type T
pub struct Iter<'a, T>(Option<Ref<'a, Node<T>>>);

pub struct List<T> {
    head: Link<T>,
    tail: Link<T>,
}
type Link<T> = Option<Rc<RefCell<Node<T>>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
    prev: Link<T>,
}

impl<T> Node<T> {
    fn new(elem: T) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Node {
            elem: elem,
            next: None,
            prev: None,
        }))
    }
}

impl<T> List<T> {
    pub fn new() -> Self {
        List {
            head: None,
            tail: None,
        }
    }

    pub fn into_iter(self) -> IntoIter<T> {
        // have to take ownership of self.
        IntoIter(self)
    }

    pub fn iter<'a>(&'a self) -> Iter<'a, T> {
        // reference cuz we don't want to move it
        Iter(self.head.as_ref().map(|h| h.borrow()))
    }

    // An easy way for us to validate if our methods make sense is if we maintain the following invariant: each node should have exactly two pointers to it.
    // Each node in the middle of the list is pointed at by its predecessor and successor,
    //  while the nodes on the ends are pointed to by the list itself.
    pub fn push_front(&mut self, elem: T) {
        // new node needs 2+links, everything else should be +0
        let new_head = Node::new(elem);
        match self.head.take() {
            Some(old_head) => {
                old_head.borrow_mut().prev = Some(new_head.clone()); // +1 new_head
                new_head.borrow_mut().next = Some(old_head.clone()); // +1 old head
                self.head = Some(new_head); // + 1 new head -1 old head
            }
            None => {
                // empty list
                self.tail = Some(new_head.clone());
                self.head = Some(new_head);
            }
        }
    }
    pub fn pop_front(&mut self) -> Option<T> {
        // both cases should be -2 pointer counts to the old head that was popped.
        self.head
            .take() //–1 old head
            .and_then(|old_head| {
                match old_head.borrow_mut().next.take() {
                    // -1 new
                    Some(new_head) => {
                        // after popping, list is non empty, we need to reassign head.
                        new_head.borrow_mut().prev.take(); // -1 for old_head
                        self.head = Some(new_head); // +1 new
                    }
                    None => {
                        // if head is empty, then we should take the tail (since this means list is empty)
                        // we took the first reference to the old head, now we need to take the second reference
                        self.tail.take(); // -1 old head (continuingƒrom line 53's Take)
                    }
                }
                Rc::try_unwrap(old_head)
                    .ok()
                    .map(|old_head| old_head.into_inner().elem)
            })
    }

    pub fn peek_front<'a>(&'a self) -> Option<Ref<'a, T>> {
        //TLDR:
        // We need as_ref since we only have &self, and we can't take ownership of head.
        // map on option is like a only apply the closure if option is Some()
        // closure is another mapping which:
        // transforms a Ref<T> into Ref<U> (where T,U are arbitrary types)
        // We get Ref from borrowing from a RefCell.
        //
        // We call borrow (refcell method) on Rc<RefCell<...>>:
        // 1. Since Rc<> implements Deref<Target = T> (it can auto-deref to inner type)
        // so rust derefs Rc<RefCell<...>> -> <RefCell<>, which we then borrow, and this returns us Ref<...>
        // We take the inner type, and use map to transform it from Node -> Node.elem
        // Convert Option<Rc<...>> to Option<&Rc<...>> since we only have &self
        self.head
            .as_ref()
            // If Some, borrow the RefCell (getting Ref<Node<T>>), then transform it
            // to Ref<T> pointing at just the elem field. Ref::map consumes the original
            // Ref<Node<T>> and reuses its borrow tracking for the new Ref<T>.
            .map(|node| Ref::map(node.borrow(), |node| &node.elem))
    }

    pub fn peek_front_mut(&mut self) -> Option<RefMut<'_, T>> {
        self.head
            .as_ref()
            .map(|node| RefMut::map(node.borrow_mut(), |node| &mut node.elem))
    }

    pub fn push_back(&mut self, elem: T) {
        let new_tail = Node::new(elem);
        match self.tail.take() {
            // -1 old
            Some(old_tail) => {
                // old tail -> new tail
                old_tail.borrow_mut().next = Some(new_tail.clone()); // + 1 new
                new_tail.borrow_mut().prev = Some(old_tail); // +1 old
                self.tail = Some(new_tail); // +1 new
                // total is + 2
            }
            None => {
                // list was previously empty.
                self.head = Some(new_tail.clone());
                self.tail = Some(new_tail);
            }
        }
    }
    pub fn pop_back(&mut self) -> Option<T> {
        self.tail.take().and_then(|old_tail| {
            // old tail exists, meaning we need to check on if its the only value in the list by checking prev.
            // if prev is Some, then we need to reassign the pointer by removing the new_tails next pointer (no longer points to old_tail)
            // and then reasssign the new tail to new tail
            // else we know its the only node (that we now popped), so we remove the head pointer as well.
            match old_tail.borrow_mut().prev.take() {
                Some(new_tail) => {
                    new_tail.borrow_mut().next.take();
                    self.tail = Some(new_tail);
                }
                None => {
                    self.head.take();
                }
            }
            // return None if unwrap is err aka no tail
            Rc::try_unwrap(old_tail).ok().map(|t| t.into_inner().elem)
        })
    }

    pub fn peek_back(&self) -> Option<Ref<'_, T>> {
        self.tail
            .as_ref()
            .map(|tail| Ref::map(tail.borrow(), |node| &node.elem))
    }
    pub fn peek_back_mut(&mut self) -> Option<RefMut<'_, T>> {
        self.tail
            .as_ref()
            .map(|t| RefMut::map(t.borrow_mut(), |n| &mut n.elem))
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop_front()
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.pop_back()
    }
}

// point is to demonstrate how difficult it was to build a fully safe deque. basically its too hard.
// lol!
// next file we will see an unsafe implementation.
// impl<'a, T> Iterator for Iter<'a, T> {
//     type Item = Ref<'a, T>;
//     fn next(&mut self) -> Option<Self::Item> {
//         // we gotta return the current element, and then increment the pointer
//         self.0.take().map(|n| {
//             self.0 = n.next.as_ref().map(|head| head.borrow());
//             Ref::map(n, |n| &n.elem)
//         })
//     }
// }
