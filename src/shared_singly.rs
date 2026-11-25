use std::rc::Rc;

/// Stack backed by shareable linked list nodes, thread unsafe.

#[derive(Debug)]
pub struct List<T> {
    head: Link<T>,
}

impl<T> List<T> {
    pub fn new() -> List<T> {
        Self { head: None }
    }

    /// Adds a value elem to the head of the list
    pub fn prepend(&self, elem: T) -> List<T> {
        let new_node = Node {
            elem,
            next: self.head.clone(),
        };
        List {
            head: Some(Rc::new(new_node)),
        }
    }

    /// Returns a list with a removed head
    pub fn tail(&self) -> List<T> {
        List {
            head: self
                .head
                .as_ref()
                .map(|node| node.next.clone())
                .and_then(|t| t),
        }
    }

    /// Returns the current head value
    pub fn head(&self) -> Option<&T> {
        Some(&self.head.as_ref()?.elem)
        // self.head.as_ref().map(|node|&node.elem)
        // match &self.head {
        //     Some(node) => {
        //         Some(&node.elem)
        //     },
        //     None => None
        // }
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        let mut head = self.head.take();
        while let Some(node) = head {
            if let Ok(mut node) = Rc::try_unwrap(node) {
                head = node.next.take();
            } else {
                break;
            }
        }
    }
}


type Link<T> = Option<Rc<Node<T>>>;
#[derive(Debug)]
struct Node<T> {
    elem: T,
    next: Link<T>,
}


#[cfg(test)]
mod test {
    use crate::shared_singly::{List};

    #[test]
    fn test_list() {
        let l = List::new();
        assert_eq!(l.head(), None);

        let l = l.prepend(32).prepend(31).prepend(30);
        assert_eq!(l.head(), Some(&30));
        assert_eq!(l.tail().head(), Some(&31));
    }
}
