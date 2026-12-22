# Send and Sync

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let data = Rc::new(5);
    let handle = thread::spawn(move || println!("{data}"));
    handle.join().unwrap();
}
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
 --> rc_send.rs:6:32
  |
6 |     let handle = thread::spawn(move || println!("{data}"));
  |                  ------------- -------^^^^^^^^^^^^^^^^^^^
  |                  |             |
  |                  |             `Rc<i32>` cannot be sent between threads safely
  |                  |             within this `{closure@rc_send.rs:6:32: 6:39}`
  |                  required by a bound introduced by this call
```

The compiler has no special rule about `Rc`. It just checks two traits:

- **`Send`**: the value can be **moved** to another thread.
- **`Sync`**: the value can be **shared** between threads, that is, `&T` is `Send`.

Neither has methods. They are only marks, and the compiler puts them on by itself: a struct is `Send` if all its fields are. That is why you will almost never write them.

| Type | Send | Sync | Reason |
|---|---|---|---|
| `i32`, `String`, `Vec<T>` | yes | yes | sharing only allows reading |
| `Rc<T>` | no | no | two threads could change the counter together |
| `RefCell<T>` | yes | no | its count of borrows isn't protected |
| `Arc<T>` | yes | yes | atomic counter, if `T` is also `Send` and `Sync` |
| `Mutex<T>` | yes | yes | one at a time, if `T` is `Send` |

`thread::spawn` asks for a closure that is `Send + 'static`. The first bound keeps out what can't cross over, and the second, what might expire.

## Reading the error

When a large type "can't be sent between threads safely", the message shows the way to the culprit, with lines such as `required because it appears within the type`. Go down to the innermost one. It is usually an `Rc` to be replaced with `Arc`, or a `RefCell` to be replaced with `Mutex`.

Next: [Async](05-async.md)
