use std::mem;

// neede IntoIter struct for borrowchecking reasons. Something needs to take ownership of the list that we are iterating over
// list moves into an interator struct once
pub struct IntoIter<T>(List<T>);

pub struct Iter<'a, T> {
    // needs lifetime here to track if the pointer to node is valid or not.
    // since iter holds ref to Node, needs to know how long is this ref valid.
    // answer is: As long as the list that created it exists.
    next: Option<&'a Node<T>>,
}

pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>,
}

pub struct List<T> {
    head: Link<T>,
}
type Link<T> = Option<Box<Node<T>>>;
struct Node<T> {
    elem: T,
    next: Link<T>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        // Creates a new list with head set to empty
        List { head: None }
    }
    pub fn into_iter(self) -> IntoIter<T> {
        IntoIter(self)
    }
    //  "The iterator I return contains references that are valid for as long as the borrow of `self` lasts."
    //    // lifetime elison here. equivalent to:
    // where <'a> declares the lifetime param,
    // and &'a self indicates we are borrowing self for lifetime a.
    // pub fn iter<'a>(&'a self) -> Iter<'a, T> {
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            // the following two lines are equivalent. I have no fucking idea why rust is like this lol.
            // next: self.head.as_ref().map(|node| &**node),
            next: self.head.as_deref(),
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
        }
    }

    pub fn push(&mut self, elem: T) {
        let new_node = Box::new(Node {
            elem: elem,
            // we have to swap here since we are only mutably borrowing self object.
            // mem::replace is an atomic swap
            next: mem::replace(&mut self.head, None),
        });
        self.head = Link::Some(new_node)
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        //convert from &mut Option<Box<Node<T>>> -> Option<&mut Box<Node<T>>>
        self.head.as_mut().map(|node| &mut node.elem)
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        // Manually iterate through the list to avoid unbounded recursion.
        // We only manipulate Links (pointers/Box<Node>) here, not the element values.
        // This is more efficient than using pop(), which would unnecessarily move
        // element values out just to drop them. Here we only deal with pointer swaps.
        let mut cur_link = self.head.take();

        // While the current link contains a node...
        while let Some(mut boxed_node) = cur_link {
            // Take ownership of the next link (pointer swap only)
            cur_link = boxed_node.next.take();
            // boxed_node goes out of scope and gets dropped here.
            // Since its next field is now Empty, no recursive drop occurs.
        }
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        // when we call map, the node var we declare is a copied reference to self.next.
        // then we deref that copied pointer, get the next value,
        // and return a reference to that element.
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        // need to add take() here since:
        // &mut does not implement Copy, so we need to take ownership of the node
        // taking it gives us exclusive reference to the node, enabling us to modify it.
        // in Non mutable Iter implementation of next, any pointer implements copy,
        // see comment there
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })
    }
}
