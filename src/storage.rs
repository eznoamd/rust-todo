use std::{fs};
use std::env;
use std::path::PathBuf;
use crate::models::Task;
use serde_json;

fn get_data_path() -> PathBuf {
    let mut path = env::var("HOME")
        .map(PathBuf::from)
        .expect("Não foi possível encontrar a pasta HOME");

    path.push(".local/share/todo_app"); // pasta dedicada
    fs::create_dir_all(&path).expect("Não foi possível criar diretório");

    path.push("tasks.json");
    path
}

pub fn init() {
    let path = get_data_path();
    if !path.exists() {
        fs::write(&path, "[]").expect("Erro ao criar o arquivo");
    }
}

pub fn load() -> Vec<Task> {
    let path = get_data_path();
    if !path.exists() {
        fs::write(&path, "[]").expect("Erro ao criar o arquivo");
    }

    fs::read_to_string(&path)
        .ok()
        .and_then(|conteudo| serde_json::from_str(&conteudo).ok())
        .unwrap_or_default()
}

pub fn save(tasks: &Vec<Task>) {
    let path = get_data_path();
    let json = serde_json::to_string_pretty(tasks).unwrap();
    fs::write(&path, json).unwrap();
}