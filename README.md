# Kstack

My custom implementation of a stack in Rust.

## Features

A stack should have the following methods:

* push(item) - O(1)
* pop() - O(1)
* peek() - O(1)

## Implementation

I'm thinking that the stack should be built with a LinkedList. We'll have a head pointer. When the list is empty, head will be None. On push, we create a new node and add to head. On peek, we take a look at the head. If there is no item, we return None. On pop, we remove the last item.

