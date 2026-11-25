/// Stack implemented with an Immutable singly linked list. Cannot be shared in threads.


use std::fmt::{Debug, Formatter};

/// Represents a Node in a linked list
pub struct Node<T> {
    elem: T,
    next: Link<T>,
}

impl<T> Node<T> {
    fn boxed(elem: T, next: Link<T>) -> Box<Self> {
        Box::from(Self { elem, next })
    }
}

impl<T: std::fmt::Debug> Debug for Node<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let some = format!("Node<{:?}>", self.elem);
        f.debug_tuple(some.as_str()).finish()
    }
}

/// An Optional heap allocated `Node` over `T`.
type Link<T> = Option<Box<Node<T>>>;

/// Represents a stack, the classical FIFO data structure, backed by a singly linked list.
/// Only the first had of the stack can be stack allocated, the rest of the nodes will
/// always be heap allocated.
#[derive(Debug)]
pub struct Stack<T> {
    head: Link<T>,
}

impl<T> Stack<T> {
    /// Creates an empty stack.
    fn new() -> Self {
        Stack { head: None }
    }

    /// Pushes a new value of type `T` onto the stack.
    fn push(&mut self, elem: T) {
        // Append at the beginning of the structure:
        // self.head.take() replaces self.head with None, passes the current
        // self.head to the new Node's next parameter, meaning: new_node -> old_head
        // and sets new_node as current head.
        let current_node = Node::boxed(elem, self.head.take());
        self.head = Some(current_node);
    }

    /// Removes the first value and returns the value.
    fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.elem
        })
    }

    /// Returns a reference of the head value.
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
        // Some(&self.head.as_ref()?.elem)
    }

    /// Returns a mutable reference of the head value.
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.elem)
    }
}

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<T> Stack<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

pub struct IntoIter<T>(Stack<T>);

impl<T> Stack<T> {
    pub fn into_iter(self) -> IntoIter<T> {
        IntoIter(self)
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        // access fields of a tuple struct numerically
        self.0.pop()
    }
}

/// Struct to wrap the mutable iteration of `Node`
pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>,
}

impl<T> Stack<T> {
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
        }
    }
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })
    }
}

#[cfg(test)]
mod test {
    use crate::immutable_singly::Stack;
    #[test]
    fn iter_mut() {
        let mut list = Stack::new();
        list.push(1);
        list.push(2);
        list.push(3);

        let mut iter = list.iter_mut();
        assert_eq!(iter.next(), Some(&mut 3));
        assert_eq!(iter.next(), Some(&mut 2));
        assert_eq!(iter.next(), Some(&mut 1));
        println!("{:?}", iter.next());
    }

    #[test]
    fn test_iter() {
        let mut list = Stack::new();
        list.push(1);
        let mut iter = list.iter();
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_peek() {
        let mut list = Stack::new();
        assert_eq!(list.peek(), None);
        assert_eq!(list.peek_mut(), None);
        list.push(1);
        list.push(2);
        list.push(3);

        assert_eq!(list.peek(), Some(&3));
        assert_eq!(list.peek_mut(), Some(&mut 3));
        list.peek_mut().map(|value| *value = 42);

        assert_eq!(list.peek(), Some(&42));
        assert_eq!(list.pop(), Some(42));
    }
    #[test]
    fn test() {
        let mut list: Stack<i32> = Stack::new();
        assert_eq!(list.pop(), None);

        list.push(1);
        assert_eq!(list.peek(), Some(&1));

        let mut list: Stack<i32> = Stack::new();
        assert_eq!(list.pop(), None);

        list.push(3);
        list.push(2);
        list.push(1);

        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), Some(2));

        list.push(4);
        list.push(5);

        assert_eq!(list.pop(), Some(5));
        assert_eq!(list.pop(), Some(4));

        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), None);
    }
}
