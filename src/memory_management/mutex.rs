pub mod first_mutex_exemple {
    use std::sync::{Arc, Mutex};
    use std::thread;

    fn with_poison() {
        let data = Arc::new(Mutex::new(42));
        let data_clone = Arc::clone(&data);

        let h = thread::spawn(move || {
            let _guard = data_clone.lock().unwrap();
            panic!("Oups!!");
        });

        let _ = h.join();

        match data.lock() {
            Ok(data) => println!("{}", *data),
            Err(poisoned) => {
                println!("Mutex empoisonné !");
                // On peut quand même récupérer la donnée
                let guard = poisoned.into_inner();
                println!("Valeur: {}", *guard);
            },
        }
    }

    pub fn run() {
        with_poison();
    }
}

pub mod with_weak_exemple {
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    struct Node {
        name: String,
        children: RefCell<Vec<Rc<Node>>>,
        parent: RefCell<Option<Weak<Node>>>
    }

    pub fn run() {
        let root = Rc::new(Node {
            name: String::from("root"),
            children: RefCell::new(vec![]),
            parent: RefCell::new(None)
        });

        let child = Rc::new(Node {
            name: String::from("child"),
            children: RefCell::new(vec![]),
            parent: RefCell::new(Some(Rc::downgrade(&root)))
        });

        root.children.borrow_mut().push(Rc::clone(&child));

        if let Some(weak_parent) = child.parent.borrow().as_ref() {
            if let Some(parent) = weak_parent.upgrade() {
                println!("Parent name: {}", parent.name);
            }
        }
    }
}