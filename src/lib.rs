use std::{sync::{mpsc, Arc, Mutex}, thread};


pub struct Worker { 
    id  : usize, 
    thread: thread::JoinHandle<()>, 
}

impl Worker { 
    fn new(id: usize,receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self { 

        let thread = thread::spawn(move || { 
            loop { 
                let message = receiver.lock().unwrap().recv();
                match message  { 
                    Ok(job) =>  { 
                        println!("Worker {id} got a job. Executing...");
                        job();
                    }
                    Err(_) => { 
                        println!("Worker {id} disconnected. Shutting down...");
                        break;
                    }
                }
            }
        });
 
        Worker { 
            id , 
            thread 
        }
    }
}

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool { 
    workers: Vec<Worker>, 
    sender : Option<mpsc::Sender<Job>>
}

impl ThreadPool {
    pub fn new(size: usize) -> Self {
        assert!(size > 0);

        let (sender,receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);
        for id in 0..size { 
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool { workers, sender : Some(sender)} 
    } 

    pub fn execute<F>(&self , f: F)
    where
        F: FnOnce() + Send + 'static,
        // FnOnce -> the closure needs to be exectued only once 
        //Send -> because we need our closure to be transferable from on thread to another 
        //'static -> because we don't know how long the thread will take to execute - so the closure is valid for the whole lifetime of the running program
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool { 

    fn drop(&mut self) { 
        //Because we need to take the ownership of sender to drop it, we wrap it in Option<T> 
        //once the sender is dropped. reciever.lock().unwrap().recv() function in Worker panics and breaks out of the loop
        drop(self.sender.take());
        for worker in  self.workers.drain(..) { 
            println!("Shutting down worker : {}", worker.id);
            worker.thread.join().unwrap();
        }
    }
}
