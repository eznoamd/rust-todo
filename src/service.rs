use crate::{
    models::Task,
    storage
};

pub fn new(name: String){
    storage::init();

    let mut tasks = storage::load();
    let id = tasks.len() as u32 + 1;

    tasks.push(Task {
        id,
        name,
        status: false
    });

    storage::save(&tasks);
}

pub fn list(){
    for task in storage::load(){
        println!("{}", task);
    }
}

pub fn done(id: u32){
    let mut tasks = storage::load();

    for task in &mut tasks {
        if task.id == id {
            task.status = true;
        }
    }

    storage::save(&tasks)
}