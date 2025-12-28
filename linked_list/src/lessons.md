# Rust Lessons

## Deref

### What is `as_deref()`?

`as_deref()` converts `Option<T>` to `Option<&T::Target>` where `T` implements `Deref`.

**Simple version**: It turns owned/smart pointer types inside an `Option` into borrowed references.

```rust
let opt: Option<String> = Some(String::from("hello"));
let borrowed: Option<&str> = opt.as_deref();  // String → &str
```

### Key Concepts

**Owned Types** - Values you directly own and control:
```rust
let s = String::from("hello");  // You own this String
let v = vec![1, 2, 3];          // You own this Vec
```

**Smart Pointers** - Wrapper types that manage heap allocation/reference counting:
- `Box<T>` - Owned pointer to heap data
- `Rc<T>` - Reference counted (shared ownership)
- `Arc<T>` - Atomic reference counted (thread-safe)

**Deref Trait** - Allows automatic conversion to borrowed forms:
- `String` derefs to `str`
- `Vec<T>` derefs to `[T]`
- `Box<T>` derefs to `T`

### Common Transformations

```rust
Option<String>  →  Option<&str>    // owned string → borrowed slice
Option<Vec<T>>  →  Option<&[T]>    // owned vec → borrowed slice
Option<Box<T>>  →  Option<&T>      // owned box → borrowed reference
```

### Practical Example

```rust
fn takes_str_slice(s: Option<&str>) {
    match s {
        Some(text) => println!("{}", text),
        None => println!("Nothing"),
    }
}

let owned: Option<String> = Some(String::from("hello"));

// Without as_deref - doesn't compile
// takes_str_slice(owned.as_ref());  // Error: expected &str, got &String

// With as_deref - works!
takes_str_slice(owned.as_deref());  // ✓ Option<&str>
```

### Key Takeaway

Think of `as_deref()` as: **"Convert owned/wrapped types into their borrowed form"**

It's not about heap vs stack - it's about converting owned types to borrowed references using the `Deref` trait.

## Self-Referential Structures (The List That Ate Itself)

### The Problem: Storing a Reference to Yourself Inside Yourself

Rust doesn't allow you to create structures that hold pointers to their own internal data. This is a **self-referential structure**, and it causes lifetime paradoxes.

### What Does Self-Referential Mean?

A self-referential structure is when you:
1. **Own some data** (like nodes in a linked list)
2. **Also store a reference pointing to that same data you own**

Here's the problematic code:

```rust
pub struct List<'a, T> {
    head: Link<T>,                    // List OWNS the nodes (via Box)
    tail: Option<&'a mut Node<T>>,    // List also has a POINTER to those owned nodes
}

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}
```

### How This Creates a Self-Reference

When you push elements, this happens:

```rust
pub fn push(&'a mut self, elem: T) {
    let new_tail = Box::new(Node { elem, next: None });
    
    let new_tail = match self.tail.take() {
        Some(old_tail) => {
            old_tail.next = Some(new_tail);
            old_tail.next.as_deref_mut()  // Creates &mut Node pointing into head's chain
        }
        None => {
            self.head = Some(new_tail);
            self.head.as_deref_mut()      // Creates &mut Node pointing into head's chain
        }
    };
    self.tail = new_tail;  // Stores reference to data we own!
}
```

**What's happening:**
- `self.head` owns the chain of nodes through `Box`
- `self.tail` stores a `&mut` reference pointing back into that same chain
- The List now owns the nodes AND borrows them at the same time

### Visual Representation

```
List owns this memory:
┌─────────────────────────────────────────────────┐
│  head: Box -> [Node A] -> [Node B] -> [Node C]  │
│                                        ▲         │
│                                        │         │
│  tail: &mut ───────────────────────────┘         │
│         (points to Node C, which is owned        │
│          by head)                                │
└─────────────────────────────────────────────────┘
```

### The Lifetime Paradox: "The List Ate Itself"

The real problem happens when you try to use this list:

```rust
let mut list = List::new();
list.push(1);  // First call: borrows `list` mutably for lifetime 'a
list.push(2);  // ERROR: Can't borrow again - already borrowed for 'a!
```

**Why it fails:**

1. `push(&'a mut self, ...)` says: "Borrow `self` for lifetime `'a`"
2. `tail: Option<&'a mut Node<T>>` says: "The list contains data with lifetime `'a`"
3. This means `'a` **must last for the entire life of the List**
4. So the first `push(1)` borrows the list **for its entire lifetime**
5. Now you can **never use the list again** - it's locked forever!

### The Errors You See

```
error[E0499]: cannot borrow `list` as mutable more than once at a time
  --> src/fifth_test.rs:13:9
   |
12 |         list.push(1);
   |         ---- first mutable borrow occurs here
13 |         list.push(2);
   |         ^^^^
   |         second mutable borrow occurs here
   |         first borrow later used here
```

The compiler is saying:
- "You borrowed `list` on line 12 for its entire lifetime"
- "You can't borrow it again on line 13 - the first borrow is still active"
- "The first borrow will be active forever because it's tied to the List's lifetime"

### Why This Compiles But Can't Be Used

Each individual function (`new`, `push`, `pop`) looks fine in isolation. Rust can verify each one separately. But when you try to actually **use** the list multiple times, the lifetime system realizes the absurdity: you've created a structure that locks itself on first use.

**Analogy:** It's like putting a lock on a box and putting the key inside the box. Once you close it, you can never open it again.

### Key Takeaway

**Never try to store references to your own internal data.** If a struct owns data (via `Box`, `Vec`, etc.), it should not also store `&` or `&mut` references pointing to that same data.

This is why most Rust data structures use **indices** or **raw pointers** (in unsafe code) instead of references when they need to point to their own internal data.
