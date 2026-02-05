use std::fmt;

struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    fn new(value: T) -> Self {
        Node { value, next: None }
    }
}

struct Kstack<T> {
    head: Option<Box<Node<T>>>,
    size: u32,
}

impl<T: fmt::Display> fmt::Display for Kstack<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut curr = &self.head;
        while let Some(curr_node) = curr {
            write!(f, "{}, ", curr_node.value)?;
            curr = &curr_node.next;
        }
        Ok(())
    }
}

impl<T> Iterator for Kstack<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.pop()
    }
}

impl<T> Kstack<T> {
    fn new() -> Self {
        Kstack { head: None, size: 0 }
    }

    fn push(&mut self, item: T) {
        let mut new_node = Box::new(Node::new(item));
        new_node.next = self.head.take();
        self.head = Some(new_node);
        self.size += 1;
    }

    fn pop(&mut self) -> Option<T> {
        match self.head.take() {
            None => None,
            Some(head_node) => {
                self.head = head_node.next;
                self.size -= 1;
                Some(head_node.value)
            }
        }
    }

    fn peek(&self) -> Option<&T> {
        match &self.head {
            None => None,
            Some(head_node) => {
                Some(&head_node.value)
            }
        }
    }
}

fn main() {
    let mut stack: Kstack<u32> = Kstack::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);

    println!("{}", stack);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_creates_empty_list() {
        let stack: Kstack<u32> = Kstack::new();
        assert_eq!(stack.head.is_none(), true);
        assert_eq!(stack.size, 0);
    }

    #[test]
    fn test_push() {
        let mut stack: Kstack<u32> = Kstack::new();
        stack.push(1);
        stack.push(2);
        stack.push(3);

        assert_eq!(stack.peek(), Some(&3));
        assert_eq!(stack.size, 3);
    }

    #[test]
    fn test_pop() {
        let mut stack: Kstack<u32> = Kstack::new();
        stack.push(1);
        stack.push(2);

        assert_eq!(stack.size, 2);

        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.size, 1);
    }

    #[test]
    fn test_pop_on_empty_stack() {
        let mut stack: Kstack<u32> = Kstack::new();
        
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.size, 0);
    }

    #[test]
    fn test_peek() {
        let mut stack: Kstack<String> = Kstack::new();
        stack.push("cat".to_string());
        stack.push("dog".to_string());
        stack.push("bird".to_string());

        let item = stack.peek();
        assert_eq!(item, Some(&"bird".to_string()));
        assert_eq!(stack.size, 3);
    }

    #[test]
    fn test_iterator() {
        let mut stack: Kstack<u32> = Kstack::new();
        stack.push(3);
        stack.push(2);
        stack.push(1);

        assert_eq!(stack.next(), Some(1));
        assert_eq!(stack.next(), Some(2));
        assert_eq!(stack.next(), Some(3));
        assert_eq!(stack.next(), None);
    }
}
