pub mod first_exemple {
    use std::{sync::Arc, thread};

    pub fn run() {
        let message = Arc::new(String::from("Hello world"));
        let msg_thread1 = Arc::clone(&message);
        let msg_thread2 = Arc::clone(&message);

        let handle1 = thread::spawn(move || {
            println!("Thread 1: {}", msg_thread1);
        });

        let handle2 = thread::spawn(move || {
            println!("Thread 2: {}", msg_thread2);
        });

        let _ = handle1.join().unwrap();
        let _ = handle2.join().unwrap();

        println!("Main: {}", message);
    }
}
